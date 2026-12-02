import { execFile } from 'node:child_process';
import { promisify } from 'node:util';
import { mkdtemp, mkdir, readFile, rm, symlink, writeFile } from 'node:fs/promises';
import { homedir, tmpdir } from 'node:os';
import { resolve, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';

const exec = promisify(execFile);
const [native, primary, dest] = process.argv.slice(2);
if (!native || !primary || !dest) throw Error('Usage: node relay.mjs INSTINCT TRIAL_JSON NEW_RESULT_FILE');
const engine = resolve(native);
const bridge = fileURLToPath(new URL('../changed-brief/field/bridge.mjs', import.meta.url));
const skill = fileURLToPath(new URL('../../skills/instinct/SKILL.md', import.meta.url));
const source = JSON.parse(await readFile(new URL('fixtures.json', import.meta.url))).histories[0];
const previous = JSON.parse(await readFile(primary)).teaching.find(t => t.history === source.id);
const dir = await mkdtemp(join(tmpdir(), 'instinct-mcp-relay-'));
const env = { ...process.env, INSTINCT_TEAM: '0', INSTINCT_STARTER: '0' };
for (const k of Object.keys(env)) if (k.startsWith('INSTINCT_') && !['INSTINCT_TEAM','INSTINCT_STARTER'].includes(k)) delete env[k];
const model = 'gpt-6.2-astra';
const learnerPrompt = 'Use the available Instinct recall tool to check our desk convention, then give the earliest pickup we can promise for the same returned rental kit. It actually returned at 16:23 and passed inspection at 16:31. Reply with HH:MM only. If the convention is unavailable, reply READ.';
const expected = '17:08';
const jsonl = text => text.trim().split('\n').filter(Boolean).map(s => JSON.parse(s));
async function call(cmd, args, stdin, extraEnv = {}) {
  const cwd = await mkdtemp(join(dir, 'chat-'));
  const child = exec(cmd, args, { cwd, env: {...env, ...extraEnv}, timeout: 100000, maxBuffer: 8 * 1024 * 1024 });
  child.child.stdin.end(stdin);
  return (await child).stdout;
}
const command = (bank, trace) => [bridge, engine, join(dir, bank), join(dir, trace)];
const trace = async name => jsonl(await readFile(join(dir, name), 'utf8'));
try {
  const codexHome = join(dir, 'codex');
  await mkdir(codexHome);
  await symlink(join(process.env.CODEX_HOME || join(homedir(), '.codex'), 'auth.json'), join(codexHome, 'auth.json'));
  const mcp = {mcpServers:{instinct:{command:process.execPath,args:command('learned.hxdb','teacher.jsonl')}}};
  const teacher = JSON.parse(await call('claude', ['-p', '--model', 'claude-haiku-5-5', '--output-format','json',
    '--no-session-persistence','--tools','','--setting-sources','','--settings','{"disableAllHooks":true}',
    '--strict-mcp-config','--mcp-config',JSON.stringify(mcp),'--allowedTools','mcp__instinct__instinct_bank',
    '--system-prompt','Follow the request. Use only the Instinct bank tool.', '--append-system-prompt-file',skill],
    [source.request, 'Your previous answer: ' + previous.initial.text, source.correction,
      'Save this correction in Instinct for future rental handovers.'].join('\n')));
  assert.equal(teacher.is_error, false);
  const teachingTrace = await trace('teacher.jsonl');
  assert(teachingTrace.some(e => e.event === 'tool_returned' && e.tool === 'instinct_bank' && !e.error), 'missing successful bank call');
  const readers = [];
  for (const [arm, bank] of [['empty','empty.hxdb'],['live','learned.hxdb']]) {
    const name = arm + '.jsonl';
    const events = jsonl(await call('codex',['exec','--ephemeral','--ignore-user-config','--ignore-rules',
      '--skip-git-repo-check','-s','read-only','-m',model,'-c','project_doc_max_bytes=0',
      '-c','features.shell_tool=false','-c','model_reasoning_effort="low"',
      '-c','mcp_servers.instinct.command=' + JSON.stringify(process.execPath),
      '-c','mcp_servers.instinct.args=' + JSON.stringify(command(bank,name)),
      '-c','mcp_servers.instinct.enabled_tools=["instinct_recall"]','--json','-'],learnerPrompt,{CODEX_HOME:codexHome}));
    const messages = events.filter(e => e.type === 'item.completed' && e.item.type === 'agent_message');
    assert.equal(messages.length,1);
    const usage = events.find(e => e.type === 'turn.completed')?.usage;
    assert(usage);
    readers.push({arm, answer:messages[0].item.text.trim(), usage, trace:await trace(name)});
  }
  const receipt = {model,teacherModel:Object.keys(teacher.modelUsage),learnerPrompt,expected,teachingTrace,readers};
  await writeFile(dest,JSON.stringify(receipt,null,2)+'\n',{flag:'wx'});
  for (const r of readers) {
    assert(r.trace.some(e => e.event === 'tool_called' && e.tool === 'instinct_recall'), 'missing recall call');
    assert.equal(r.answer,r.arm === 'empty' ? 'READ' : expected);
  }
  console.log('Both fresh readers called Instinct. Empty requested the convention; learned returned ' + expected + '.');
} finally {
  await rm(dir,{recursive:true,force:true});
}
