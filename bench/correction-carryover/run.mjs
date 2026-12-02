import { execFile } from 'node:child_process';
import { promisify } from 'node:util';
import { mkdtemp, mkdir, readFile, writeFile, rm, symlink, rename } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { homedir, tmpdir } from 'node:os';

const exec = promisify(execFile);
const fixture = JSON.parse(await readFile(new URL('fixtures.json', import.meta.url), 'utf8'));
const replay = process.argv[2] === '--replay';
const [binary, destination] = process.argv.slice(replay ? 3 : 2);
if (!binary || !destination) throw Error('Usage: node run.mjs INSTINCT NEW_OUTPUT_DIRECTORY or node run.mjs --replay INSTINCT TRIAL_JSON');
const engine = resolve(binary);
const output = resolve(destination);
if (!replay) await mkdir(output); // a new run may never overwrite an old result
const scratch = await mkdtemp(join(tmpdir(), 'instinct-carry-'));
const empty = join(scratch, 'empty.hxdb');
const bank = join(scratch, 'learned.hxdb');
const models = { claude: 'claude-haiku-5-5', codex: 'gpt-6.2-astra' };
const limits = { timeout: 90000, maxBuffer: 8 * 1024 * 1024 };
const result = { models, teaching: [], contexts: {}, rows: [] };

async function save() {
  const name = join(output, 'trial.json');
  await writeFile(name + '.tmp', JSON.stringify(result, null, 2) + '\n');
  await rename(name + '.tmp', name);
}

async function native(store, args, stdin = '') {
  const proc = exec(engine, [...args, '--store', store], {
    ...limits, cwd: scratch, env: { INSTINCT_TEAM: '0', INSTINCT_STARTER: '0' }
  });
  proc.child.stdin.end(stdin);
  return (await proc).stdout.trim();
}

async function ask(host, prompt) {
  const cwd = await mkdtemp(join(scratch, 'chat-'));
  if (host === 'claude') {
    const proc = exec('claude', ['-p', '--model', models.claude, '--safe-mode', '--tools', '',
      '--settings', '{"disableAllHooks":true}', '--setting-sources', '', '--strict-mcp-config',
      '--mcp-config', '{"mcpServers":{}}', '--no-session-persistence', '--output-format', 'json',
      '--system-prompt', 'Follow the supplied request. Use no tools.'], { ...limits, cwd });
    proc.child.stdin.end(prompt);
    const r = JSON.parse((await proc).stdout);
    if (r.is_error || r.subtype !== 'success' || r.num_turns !== 1 || !r.modelUsage?.[models.claude]) {
      throw Error('Claude returned an unexpected model, error or multi-turn result.');
    }
    const u = r.usage;
    return { text: r.result.trim(), input: u.input_tokens + u.cache_creation_input_tokens + u.cache_read_input_tokens,
      cached: u.cache_read_input_tokens, output: u.output_tokens };
  }
  const proc = exec('codex', ['exec', '--ephemeral', '--ignore-user-config', '--ignore-rules',
    '--skip-git-repo-check', '-s', 'read-only', '-m', models.codex,
    '-c', 'project_doc_max_bytes=0', '-c', 'features.shell_tool=false',
    '-c', 'model_reasoning_effort="low"', '--json', '-'], {
    ...limits, cwd, env: { ...process.env, CODEX_HOME: join(scratch, 'codex') }
  });
  proc.child.stdin.end(prompt);
  const events = (await proc).stdout.trim().split('\n').map(line => JSON.parse(line));
  const items = events.filter(e => e.type === 'item.completed').map(e => e.item);
  const answers = items.filter(item => item.type === 'agent_message');
  const usage = events.find(e => e.type === 'turn.completed')?.usage;
  if (!usage || answers.length !== 1 || items.some(i => !['agent_message', 'reasoning'].includes(i.type))) {
    throw Error('Codex returned an incomplete turn, used tools or produced extra messages.');
  }
  return { text: answers[0].text.trim(), input: usage.input_tokens, cached: usage.cached_input_tokens,
    output: usage.output_tokens };
}

const system = 'Complete the work request below. Use prior experience only where applicable. If you need the desk convention, reply with exactly READ to request the reference card. Otherwise return only the requested deliverable.';
const arms = ['empty', 'paste', 'live'];
const keys = ['title', 'when', 'found', 'how', 'evidence'];

async function renderContexts(teaching) {
  const contexts = {};
  const paste = 'Select only the methods applicable to the current request. Use none if none apply.\n' +
    await native(bank, ['show', ...teaching.map(t => t.id)]);
  for (const c of fixture.cases) {
    const hook = store => native(store, ['prompt'], JSON.stringify({prompt: c.request}));
    contexts[c.id] = { empty: await hook(empty), paste, live: await hook(bank) };
  }
  return contexts;
}

async function bankLesson(lesson) {
  const receipt = await native(bank, ['bank', ...keys.flatMap(k => ['--' + k, lesson[k]])]);
  const id = /^banked (in-[\w-]+)/.exec(receipt)?.[1];
  if (!id) throw Error('Missing bank receipt');
  return id;
}

async function replayContexts() {
  const recorded = JSON.parse(await readFile(output, 'utf8'));
  const seeded = [];
  for (const t of recorded.teaching) seeded.push({ ...t, id: await bankLesson(t.lesson) });
  const fresh = await renderContexts(seeded);
  for (const c of fixture.cases) {
    for (const arm of arms) {
      let expected = recorded.contexts[c.id][arm];
      for (const [i, t] of recorded.teaching.entries()) {
        expected = expected.replaceAll('[' + t.id + ']', '[' + seeded[i].id + ']');
      }
      if (fresh[c.id][arm] !== expected) throw Error('Native replay mismatch for ' + c.id + '/' + arm);
    }
  }
  console.log('Reproduced all 21 context packets from the extracted lessons.');
}

async function generate() {
  await mkdir(join(scratch, 'codex'));
  await symlink(join(process.env.CODEX_HOME || join(homedir(), '.codex'), 'auth.json'), join(scratch, 'codex/auth.json'));
  for (const h of fixture.histories) {
    const initial = await ask('claude', h.request);
    const extraction = await ask('claude', [
      'Extract one reusable method from this exchange. Keep project exceptions. Do not retain old example values except standing policy parameters.',
      'Return plain JSON with exactly five nonempty string fields: title, when, found, how, evidence.',
      'In evidence briefly describe the user correction. No markdown.',
      'User: ' + h.request, 'Assistant: ' + initial.text, 'User correction: ' + h.correction
    ].join('\n'));
    const lesson = JSON.parse(extraction.text.replace(/^\x60{3}(?:json)?\s*|\s*\x60{3}$/g, ''));
    if (Object.keys(lesson).length !== keys.length || keys.some(k => typeof lesson[k] !== 'string' || !lesson[k].trim())) {
      throw Error('Invalid extracted lesson');
    }
    const id = await bankLesson(lesson);
    result.teaching.push({ history: h.id, initial, extraction, lesson, id });
    await save();
  }
  result.contexts = await renderContexts(result.teaching);
  await save();
  // One decision at a time per harness; both see the same briefs and independent turns.
  const streams = await Promise.all(Object.keys(models).map(async (host, h) => {
    const rows = [];
    for (const [i, c] of fixture.cases.entries()) {
      for (let j = 0; j < arms.length; j++) {
        const arm = arms[(i + j + h) % arms.length];
        const prompt = [system, 'Prior experience:', result.contexts[c.id][arm], 'Work request:', c.request].join('\n');
        const row = { host, case: c.id, arm, calls: [] };
        try {
          const first = await ask(host, prompt);
          row.calls.push(first);
          if (first.text === 'READ') {
            row.calls.push(await ask(host, prompt + '\nDesk reference card: ' + fixture.cards[c.card] +
              '\nNow complete the work request. Return only the deliverable.'));
          }
        } catch (error) {
          // Raw CLI diagnostics can contain the prompt and machine-specific context.
          row.error = 'provider or transport failure: ' + (error.code ?? error.name);
        }
        rows.push(row);
        await writeFile(join(output, host + '.json'), JSON.stringify(rows, null, 2) + '\n');
        console.log(host, c.id, arm, row.error ?? row.calls.map(x => x.text).join(' -> '));
      }
    }
    return rows;
  }));
  result.rows = streams.flat();
  await save();
}

try {
  if (replay) await replayContexts();
  else await generate();
} finally {
  await rm(scratch, { recursive: true, force: true });
}
