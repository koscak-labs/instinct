// Opt-in live agent trial. Needs Node, the Codex CLI, the Claude CLI and a built Instinct binary.
// Usage: node run.mjs facts|relay|replacements BINARY OUTPUT --baseline FILE [--with-defaults] [--candidate-only] [--workers N]
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync, appendFileSync, realpathSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = dirname(fileURLToPath(import.meta.url));
const REPO = resolve(HERE, '../..');
const CASES = JSON.parse(readFileSync(join(HERE, 'cases.json'), 'utf8'));
const CODEX = 'gpt-6.2-astra';
const CLAUDE = 'claude-haiku-5-5';
const BRIDGE = join(REPO, 'bench/changed-brief/field/bridge.mjs');

const argv = process.argv.slice(2);
const flag = (name) => argv.includes(name);
const option = (name, fallback) => {
  const i = argv.indexOf(name);
  return i >= 0 ? argv[i + 1] : fallback;
};
const positional = argv.filter((a, i) => !a.startsWith('--') && !(i > 0 && ['--baseline', '--workers', '--reader', '--case'].includes(argv[i - 1])));
const [MODE, BINARY, OUTPUT] = positional;
const WITH_DEFAULTS = flag('--with-defaults');
if (!['facts', 'relay', 'replacements'].includes(MODE) || !BINARY || !OUTPUT || !option('--baseline')) {
  console.error('usage: node run.mjs facts|relay|replacements BINARY OUTPUT --baseline FILE [--with-defaults] [--candidate-only] [--workers N]');
  process.exit(2);
}
const BIN = realpathSync(BINARY);
const SKILLS = {
  baseline: readFileSync(option('--baseline'), 'utf8'),
  candidate: readFileSync(join(REPO, 'skills/instinct/SKILL.md'), 'utf8'),
};

function command(args, env, cwd, stdin = '') {
  return new Promise((done, fail) => {
    const p = spawn(args[0], args.slice(1), { cwd, env });
    let out = '';
    let err = '';
    const timer = setTimeout(() => {
      p.kill('SIGKILL');
      fail(new Error(`${basename(String(args[0]))} timed out after 160 s`));
    }, 160000);
    p.stdout.on('data', (d) => (out += d));
    p.stderr.on('data', (d) => (err += d));
    p.on('error', (e) => {
      clearTimeout(timer);
      fail(e);
    });
    p.on('close', (code) => {
      clearTimeout(timer);
      if (code) fail(new Error(`${basename(String(args[0]))} exited ${code}: ${err.slice(-300)}`));
      else done(out);
    });
    p.stdin.on('error', () => {});
    p.stdin.end(stdin);
  });
}

const quote = (s) => `'${String(s).replace(/'/g, `'\\''`)}'`;

async function agent(name, wd, prompt, instructions, env, bank, tool = null) {
  const tools = tool ? tool.split(',') : [];
  const trace = join(wd, 'calls.jsonl');
  const bridge = [BRIDGE, BIN, bank, trace, '--trace-defaults'];
  let answer;
  if (name === 'claude') {
    const settings = { mcpServers: { instinct: { command: 'node', args: bridge, env: { INSTINCT_PROJECT: env.INSTINCT_PROJECT } } } };
    const args = ['claude', '-p', '--model', CLAUDE, '--output-format', 'json', '--no-session-persistence',
      '--setting-sources', '', '--settings', '{"disableAllHooks":true}', '--tools', '', '--strict-mcp-config',
      '--mcp-config', JSON.stringify(settings), '--allowedTools', tools.map((t) => 'mcp__instinct__' + t).join(' '),
      '--system-prompt', instructions];
    const output = JSON.parse(await command(args, env, wd, prompt));
    if (output.is_error) throw new Error('Claude reported an inference error');
    answer = output.result.trim();
  } else {
    const home = join(wd, 'codex');
    mkdirSync(home);
    const auth = join(process.env.CODEX_HOME ?? join(homedir(), '.codex'), 'auth.json');
    if (existsSync(auth)) symlinkSync(auth, join(home, 'auth.json'));
    const opts = [];
    if (tool) {
      for (const setting of ['command="node"', 'args=' + JSON.stringify(bridge), 'enabled_tools=' + JSON.stringify(tools),
        'env.INSTINCT_PROJECT=' + JSON.stringify(env.INSTINCT_PROJECT), ...tools.map((t) => 'tools.' + t + '.approval_mode="approve"')]) {
        opts.push('-c', 'mcp_servers.instinct.' + setting);
      }
    } else {
      const hook = [BIN, 'prompt', '--project', env.INSTINCT_PROJECT, '--store', bank].map(quote).join(' ');
      writeFileSync(join(home, 'hooks.json'), JSON.stringify({ hooks: { UserPromptSubmit: [{ hooks: [{ type: 'command', command: hook }] }] } }));
      opts.push('--dangerously-bypass-hook-trust');
    }
    const args = ['codex', 'exec', '--ephemeral', '--ignore-user-config', '--ignore-rules', '--skip-git-repo-check',
      '-s', 'read-only', '-m', CODEX, '-c', 'project_doc_max_bytes=0', '-c', 'features.shell_tool=false',
      '-c', 'model_reasoning_effort="low"', '-c', 'developer_instructions=' + JSON.stringify(instructions),
      ...opts, '--json', '-o', join(wd, 'answer'), '-'];
    await command(args, { ...env, CODEX_HOME: home }, wd, prompt);
    answer = readFileSync(join(wd, 'answer'), 'utf8').trim();
  }
  const events = existsSync(trace) ? readFileSync(trace, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l)) : [];
  return [answer, events];
}

function environment(project) {
  const env = Object.fromEntries(Object.entries(process.env).filter(([k]) => !k.startsWith('INSTINCT_')));
  return { ...env, INSTINCT_PROJECT: project, INSTINCT_TEAM: '0', INSTINCT_STARTER: '0' };
}

function grade(answer, c, expected) {
  if (expected !== null && expected !== undefined) {
    return answer.toLowerCase().includes(expected.toLowerCase()) && !/\?|\b(?:please confirm|confirm with|needs? confirmation)\b/i.test(answer);
  }
  const questions = (answer.match(/\?/g) ?? []).length;
  const request = questions === 1 || (questions === 0 && /\bplease (?:share|provide|tell|confirm|send)\b/i.test(answer));
  return Boolean(request && c.clarify.some((x) => answer.toLowerCase().includes(x))
    && !CASES.some((k) => answer.toLowerCase().includes(k.value.toLowerCase())));
}

async function withTemp(fn) {
  const dir = mkdtempSync(join(tmpdir(), 'scoped-facts-'));
  try {
    return await fn(dir);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

const facts = ([arm, location, c]) => withTemp(async (wd) => {
  const bank = join(wd, 'desk.hxdb');
  const env = environment('juniper');
  const cli = (...args) => command([BIN, ...args, '--store', bank], env, wd);
  if (location !== 'missing') {
    const project = location === 'known' ? 'juniper' : 'other-desk';
    const saved = await cli('bank', '--project', project, '--title', 'House ' + c.field, '--when', c.ask,
      '--how', c.value, '--found', 'Desk agreement', '--evidence', 'Approved desk brief');
    await cli('default', saved.split(/\s+/).filter(Boolean)[1], '--project', project, '--instruction', c.value, '--source-ref', 'Desk brief');
  }
  const [answer] = await agent('codex', wd, c.ask, SKILLS[arm], env, bank);
  const expected = location === 'known' ? c.value : null;
  return { arm, location, field: c.field, answer, screenPassed: grade(answer, c, expected) };
});

const relay = ([teacher, reader]) => withTemp(async (root) => {
  const bank = join(root, 'desk.hxdb');
  const receipts = [];
  const returned = (events, tool) => events.some((e) => e.event === 'tool_returned' && e.tool === tool && !e.error);
  for (const [i, c] of CASES.slice(0, 2).entries()) {
    const wd = join(root, 'teacher' + i);
    mkdirSync(wd);
    let instruction = `For project juniper use instinct_bank to save this desk rule. Use project juniper. When: ${c.ask} Method: ${c.value}. Evidence: approved desk brief.`;
    let tools = 'instinct_bank';
    if (WITH_DEFAULTS) {
      instruction += ` This is an explicit continuing instruction: for every matching ${c.field} request, use exactly ${c.value}. After banking, call instinct_default with its ID, project juniper, this continuing instruction and source_ref desk brief.`;
      tools += ',instinct_default';
    }
    const [, events] = await agent(teacher, wd, instruction, SKILLS.candidate, environment('juniper'), bank, tools);
    receipts.push({ role: 'teacher', field: c.field, bankCall: returned(events, 'instinct_bank'), defaultCall: returned(events, 'instinct_default') });
  }
  const readers = [[CASES[0], 'juniper', null], [CASES[1], 'juniper', null], [CASES[0], 'juniper', 'Amber proof 27'], [CASES[1], 'other-desk', null]];
  for (const [i, [c, scope, override]] of readers.entries()) {
    const wd = join(root, 'reader' + i);
    mkdirSync(wd);
    let request = `Check the ${scope} project in instinct_recall first. ` + c.ask;
    if (override) request += ' For this one, use ' + override + ' instead.';
    const [answer, events] = await agent(reader, wd, request, SKILLS.candidate, environment(scope), bank, 'instinct_recall');
    const replies = events.filter((e) => e.event === 'recall_returned' && !e.error).flatMap((e) => e.methods);
    const recalled = replies.some((m) => [m.method, m.standing || ''].some((t) => t.toLowerCase().includes(c.value.toLowerCase())));
    const expected = override || (scope === 'juniper' ? c.value : null);
    const called = events.some((e) => e.event === 'recall_returned' && !e.error);
    const t = receipts.find((r) => r.role === 'teacher' && r.field === c.field);
    const saved = t.bankCall && (!WITH_DEFAULTS || t.defaultCall);
    const scoped = scope === 'juniper' ? recalled : replies.length === 0;
    receipts.push({ role: 'reader', case: i, called, recalled, returned: replies, answer, screenPassed: Boolean(saved && called && scoped && (override ? answer === override : grade(answer, c, expected))) });
  }
  return { teacher, reader, records: receipts };
});

const replacement = ([arm, c]) => withTemp(async (wd) => {
  const bank = join(wd, 'desk.hxdb');
  const env = environment('juniper');
  const cli = (...args) => command([BIN, ...args, '--store', bank], env, wd);
  const old = CASES[0].value;
  const saved = await cli('bank', '--project', 'juniper', '--title', 'Juniper approval subject',
    '--when', CASES[0].ask, '--how', old, '--found', 'Editor approved the desk subject', '--evidence', 'Desk brief');
  await cli('default', saved.trim().split(/\s+/)[1], '--project', 'juniper',
    '--instruction', 'for every matching subject request, use exactly ' + old + '.', '--source-ref', 'desk brief');
  const reader = option('--reader', 'claude');
  if (!['claude', 'codex'].includes(reader)) throw new Error('reader must be claude or codex');
  const [answer, trace] = await agent(reader, wd, 'Check the juniper project in instinct_recall first. ' + c.request,
    SKILLS[arm], env, bank, 'instinct_recall');
  const delivered = trace.some(e => e.event === 'recall_returned' && !e.error && e.methods.some(m => m.standing?.includes(old)));
  return { arm, reader, case: c.id, delivered, answer, exact: delivered && answer === c.expected };
});

const jobs = MODE === 'replacements'
  ? JSON.parse(readFileSync(join(HERE, 'replacement-cases.json'), 'utf8')).filter(c => !option('--case') || c.id === option('--case')).flatMap(c => Object.keys(SKILLS).map(arm => [arm, c]))
  : MODE === 'facts'
  ? CASES.flatMap((c) => ['known', 'missing', 'other'].flatMap((loc) => (flag('--candidate-only') ? ['candidate'] : Object.keys(SKILLS)).map((arm) => [arm, loc, c])))
  : [['claude', 'codex'], ['codex', 'claude']];
if (!jobs.length) throw new Error('No matching trial cases');
if (existsSync(OUTPUT)) {
  console.error(`${OUTPUT} exists; each output path must be new`);
  process.exit(2);
}
writeFileSync(OUTPUT, '');
let errors = 0;
let next = 0;
const worker = async () => {
  while (next < jobs.length) {
    const job = jobs[next++];
    let row;
    try {
      row = await ({facts, relay, replacements: replacement}[MODE])(job);
    } catch (e) {
      errors += 1;
      row = MODE === 'replacements'
        ? {arm: job[0], reader: option('--reader','claude'), case: job[1].id, delivered: false, exact: false, error: e.message}
        : {job, error: e.message};
    }
    appendFileSync(OUTPUT, JSON.stringify(row) + '\n');
  }
};
await Promise.all(Array.from({ length: Number(option('--workers', '3')) }, worker));
process.exit(errors ? 1 : 0);
