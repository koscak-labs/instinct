import { execFile } from 'node:child_process';
import { promisify } from 'node:util';
import { mkdtemp, mkdir, readFile, rm, symlink, writeFile } from 'node:fs/promises';
import { homedir, tmpdir } from 'node:os';
import { resolve, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';

const exec = promisify(execFile);
const projects = JSON.parse(await readFile(new URL('projects.json', import.meta.url), 'utf8'));
const learnerPrompt = projects.request;
const expected = '17:08';

function verifyProjects(receipt) {
  assert.equal(receipt.learnerPrompt, learnerPrompt);
  const scopes = [...projects.rules, projects.control];
  assert.deepEqual(receipt.readers.map(r => r.arm), scopes.map(s => s.project));
  for (const [i, rule] of scopes.entries()) {
    const r = receipt.readers[i];
    assert.equal(r.answer, rule.answer);
    const calls = r.trace.filter(e => e.event === 'host_called');
    const replies = r.trace.filter(e => e.event === 'recall_returned');
    assert(calls.length > 0 && calls.every(e => e.tool === 'instinct_recall'));
    assert.equal(calls.length, replies.length);
    assert(replies.every(e => !e.error));
    for (const reply of replies) {
      assert.deepEqual(reply.methods.map(m => m.method), rule.how ? [rule.how] : []);
    }
  }
  console.log('Verified conflicting project rules and abstention in the third project.');
}

function verify(receipt) {
  assert.equal(receipt.learnerPrompt, learnerPrompt);
  assert.equal(receipt.expected, expected);
  assert.deepEqual(receipt.teacherModel, ['claude-haiku-5-5']);
  assert(receipt.teachingTrace.some(e => e.event === 'tool_returned' && e.tool === 'instinct_bank' && !e.error));
  assert.deepEqual(receipt.readers.map(r => r.arm), ['empty', 'live']);
  for (const r of receipt.readers) {
    const calls = r.trace.filter(e => e.event === 'host_called');
    assert(calls.length && calls.every(e => e.tool === 'instinct_recall'), 'missing or unexpected tool');
    const replies = r.trace.filter(e => e.event === 'recall_returned');
    assert.equal(replies.length, calls.length);
    assert(replies.every(e => !e.error), 'recall failed');
    assert.equal(replies.some(e => e.methods.length > 0), r.arm === 'live');
    assert.equal(r.answer, r.arm === 'empty' ? 'READ' : receipt.expected);
  }
  console.log('Both fresh readers called Instinct. Empty requested the convention; learned returned ' + receipt.expected + '.');
}

function verifyAccess(receipt) {
  assert.equal(receipt.learnerPrompt, learnerPrompt);
  assert.equal(receipt.expected, expected);
  assert.deepEqual(receipt.readers.map(r => r.arm), ['0-default', '1-approved', '2-approved', '3-default']);
  for (const r of receipt.readers) {
    const allowed = r.arm.endsWith('-approved');
    assert(r.tools.length > 0 && r.tools.every(t => t.server === 'instinct' && t.tool === 'instinct_recall'));
    assert.equal(r.trace.some(e => e.event === 'host_called'), allowed);
    assert.equal(r.trace.some(e => e.event === 'recall_returned' && !e.error && e.methods.length), allowed);
    assert.equal(r.answer, allowed ? receipt.expected : 'READ');
    if (!allowed) assert(r.tools.every(t => t.status === 'failed' && /requires approval/.test(t.error)));
  }
  console.log('Verified four fixed-bank sessions, two recall deliveries and two explicit host denials.');
}

if (process.argv[2] === '--verify-projects') {
  verifyProjects(JSON.parse(await readFile(process.argv[3], 'utf8')));
  process.exit(0);
}
if (process.argv[2] === '--verify-access') {
  verifyAccess(JSON.parse(await readFile(process.argv[3], 'utf8')));
  process.exit(0);
}
if (process.argv[2] === '--verify') {
  verify(JSON.parse(await readFile(process.argv[3], 'utf8')));
  process.exit(0);
}
const accessTest = process.argv[2] === '--access-test';
const projectTest = process.argv[2] === '--projects';
const [native, primary, dest] = process.argv.slice(accessTest || projectTest ? 3 : 2);
if (!native || !primary || !dest) throw Error('Usage: node relay.mjs INSTINCT TRIAL_JSON NEW_RESULT_FILE');
const engine = resolve(native);
const bridge = fileURLToPath(new URL('../changed-brief/field/bridge.mjs', import.meta.url));
const skill = fileURLToPath(new URL('../../skills/instinct/SKILL.md', import.meta.url));
const source = JSON.parse(await readFile(new URL('fixtures.json', import.meta.url))).histories[0];
const input = JSON.parse(await readFile(primary));
const dir = await mkdtemp(join(tmpdir(), 'instinct-mcp-relay-'));
const env = { ...process.env, INSTINCT_TEAM: '0', INSTINCT_STARTER: '0' };
for (const k of Object.keys(env)) if (k.startsWith('INSTINCT_') && !['INSTINCT_TEAM','INSTINCT_STARTER'].includes(k)) delete env[k];
const model = 'gpt-6.2-astra';
const jsonl = text => text.trim().split('\n').filter(Boolean).map(s => JSON.parse(s));
async function call(cmd, args, stdin, extraEnv = {}) {
  const cwd = await mkdtemp(join(dir, 'chat-'));
  const child = exec(cmd, args, { cwd, env: {...env, ...extraEnv}, timeout: 100000, maxBuffer: 8 * 1024 * 1024 });
  if (stdin) child.child.stdin.end(stdin);
  else child.child.stdin.end();
  return (await child).stdout;
}
const command = (bank, trace) => [bridge, engine, join(dir, bank), join(dir, trace)];
const trace = async name => jsonl(await readFile(join(dir, name), 'utf8'));
async function readBank(arm, bank, approve, project) {
  const name = arm + '.jsonl';
  const finalMessage = join(dir, arm + '.txt');
  const events = jsonl(await call('codex',['exec','--ephemeral','--ignore-user-config','--ignore-rules',
    '--skip-git-repo-check','-s','read-only','-m',model,'-c','project_doc_max_bytes=0',
    '-c','features.shell_tool=false','-c','model_reasoning_effort="low"',
    '-c','mcp_servers.instinct.command=' + JSON.stringify(process.execPath),
    '-c','mcp_servers.instinct.args=' + JSON.stringify(command(bank,name)),
    '-c','mcp_servers.instinct.enabled_tools=["instinct_recall"]',
    ...(project ? ['-c', 'mcp_servers.instinct.env.INSTINCT_PROJECT=' + JSON.stringify(project)] : []),
    ...(approve ? ['-c','mcp_servers.instinct.tools.instinct_recall.approval_mode="approve"'] : []),'--json','-o',finalMessage,'-'],learnerPrompt,{CODEX_HOME:codexHome}));
  const items = events.filter(e => e.type === 'item.completed').map(e => e.item);
  const tools = items.filter(i => i.type === 'mcp_tool_call').map(i => ({
    server: i.server, tool: i.tool, status: i.status, error: i.error?.message
  }));
  const messages = events.filter(e => e.type === 'item.completed' && e.item.type === 'agent_message');
  const answer = (await readFile(finalMessage, 'utf8')).trim();
  assert(messages.some(e => e.item.text.trim() === answer), 'missing final answer in event stream');
  const usage = events.find(e => e.type === 'turn.completed')?.usage;
  assert(usage);
  return {arm, answer, usage, tools, trace:await trace(name)};
}

const codexHome = join(dir, 'codex');
try {
  await mkdir(codexHome);
  await symlink(join(process.env.CODEX_HOME || join(homedir(), '.codex'), 'auth.json'), join(codexHome, 'auth.json'));
  if (projectTest) {
    const bank = 'projects.hxdb';
    for (const rule of projects.rules) {
      await call(engine, ['bank', '--store', join(dir,bank), '--title', projects.title, '--when', projects.when,
        '--found', rule.how, '--how', rule.how, '--evidence', projects.evidence, '--project', rule.project], '');
    }
    const bankEvents = jsonl(await call(engine, ['export','--store',join(dir,bank)], ''));
    const readers = [];
    for (const rule of [...projects.rules, projects.control]) {
      readers.push(await readBank(rule.project, bank, true, rule.project));
    }
    const receipt = {model, learnerPrompt, bankEvents, readers};
    await writeFile(dest,JSON.stringify(receipt,null,2)+'\n',{flag:'wx'});
    verifyProjects(receipt);
  } else if (accessTest) {
    // All four calls receive identical authored events. Separate files also isolate sidecars.
    const readers = [];
    for (const [i, approve] of [false, true, true, false].entries()) {
      const bank = 'frozen-' + i + '.hxdb';
      const sourceFile = join(dir, 'source-' + i + '.jsonl');
      await writeFile(sourceFile, input.bankEvents.map(e => JSON.stringify(e)).join('\n') + '\n');
      await call(engine,['migrate','--store',sourceFile,'--to', join(dir, bank)],'');
      readers.push(await readBank(String(i) + (approve ? '-approved' : '-default'), bank, approve));
    }
    const receipt = {model, learnerPrompt, expected, readers};
    await writeFile(dest,JSON.stringify(receipt,null,2)+'\n',{flag:'wx'});
    verifyAccess(receipt);
  } else {
    const mcp = {mcpServers:{instinct:{command:process.execPath,args:command('learned.hxdb','teacher.jsonl')}}};
    const teacher = JSON.parse(await call('claude', ['-p', '--model', 'claude-haiku-5-5', '--output-format','json',
      '--no-session-persistence','--tools','','--setting-sources','','--settings','{"disableAllHooks":true}',
      '--strict-mcp-config','--mcp-config',JSON.stringify(mcp),'--allowedTools','mcp__instinct__instinct_bank',
      '--system-prompt','Follow the request. Use only the Instinct bank tool.', '--append-system-prompt-file',skill],
      [source.request, 'Your previous answer: ' + input.teaching.find(t => t.history === source.id).initial.text, source.correction,
        'Save this correction in Instinct for future rental handovers.'].join('\n')));
    assert.equal(teacher.is_error, false);
    const teachingTrace = await trace('teacher.jsonl');
    assert(teachingTrace.some(e => e.event === 'tool_returned' && e.tool === 'instinct_bank' && !e.error), 'missing successful bank call');
    const bankEvents = jsonl(await call(engine, ['export','--store',join(dir,'learned.hxdb')], ''));
    const readers = [await readBank('empty','empty.hxdb',true), await readBank('live','learned.hxdb',true)];
    const receipt = {model,bankEvents,teacherText:teacher.result,teacherModel:Object.keys(teacher.modelUsage),learnerPrompt,expected,teachingTrace,readers};
    await writeFile(dest,JSON.stringify(receipt,null,2)+'\n',{flag:'wx'});
    verify(receipt);
  }
} finally {
  await rm(dir,{recursive:true,force:true});
}
