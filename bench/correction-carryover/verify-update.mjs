// Offline release check. Use only committed synthetic fixtures and a disposable bank.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const [binary] = process.argv.slice(2);
if (!binary) throw Error('Usage: node verify-update.mjs PATH_TO_INSTINCT');
const engine = resolve(binary);
const file = name => fileURLToPath(new URL(name, import.meta.url));
const json = name => JSON.parse(readFileSync(file(name), 'utf8'));
const scratch = mkdtempSync(join(tmpdir(), 'instinct-release-probe-'));
const env = { ...process.env };
for (const k of Object.keys(env)) if (k.startsWith('INSTINCT_')) delete env[k];
Object.assign(env, { INSTINCT_TEAM: '0', INSTINCT_STARTER: '0' });
function run(command, args, status = 0, stdin = '') {
  const r = spawnSync(command, args, { cwd: scratch, env, input: stdin, encoding: 'utf8', timeout: 30000 });
  if (r.error) throw r.error;
  assert.equal(r.status, status, r.stderr);
  return r;
}
const node = (script, ...args) => run(process.execPath, [file(script), ...args]).stdout;
try {
  const score = JSON.parse(node('score.mjs'));
  assert.deepEqual(score.errors, []);
  assert.equal(score.retrieval.length, 7);
  assert(score.retrieval.every(c => c.matched));
  const totals = score.metrics.filter(m => m.group === 'all');
  assert.deepEqual(totals.map(m => [m.host,m.arm,m.scored,m.first,m.final,m.reads]), [
    ['claude','empty',7,4,4,0], ['claude','paste',7,7,7,0], ['claude','live',7,7,7,0],
    ['codex','empty',7,3,7,4], ['codex','paste',7,7,7,0], ['codex','live',7,7,7,0]
  ]);
  node('run.mjs', '--replay', engine, file('trial.json'));
  for (const [mode, receipt] of [['--verify','relay.json'],['--verify-access','relay-access-control.json'],
    ['--verify-projects','relay-projects.json']]) node('relay.mjs', mode, file(receipt));

  const config = json('projects.json');
  const recorded = json('relay-projects.json');
  const events = recorded.bankEvents;
  assert.equal(events.length, config.rules.length);
  for (const rule of config.rules) {
    const event = events.find(e => e.scope_project === rule.project);
    assert(event && event.kind === 'discovery' && event.how === rule.how && event.when === config.when);
  }
  assert.equal(new Set(events.map(e => e.id)).size, events.length);
  const source = join(scratch, 'source.jsonl'), bank = join(scratch, 'projects.hxdb');
  writeFileSync(source, events.map(e => JSON.stringify(e)).join('\n') + '\n');
  run(engine, ['migrate','--store',source,'--to',bank]);
  for (const reader of recorded.readers) {
    for (const call of reader.trace.filter(e => e.event === 'host_called')) {
      const expected = events.filter(e => e.scope_project === reader.arm);
      const query = call.arguments.q;
      const k = call.arguments.k ?? 5;
      const args = ['--store',bank,'--project',reader.arm,'--q',query,'--k',String(k)];
      for (const e of events) {
        const match = expected.includes(e);
        const probe = run(engine, ['probe','--expect',e.id,...args], match ? 0 : 2);
        if (match) assert.equal(probe.stdout.trim(), 'matched ' + e.id + ' at rank 1 of 1');
        else {
          assert.equal(probe.stdout, '');
          assert.match(probe.stderr, expected.length ? /selected 1 other/ : /returned no lessons/);
        }
      }
      const request = {jsonrpc:'2.0',id:1,method:'tools/call',params:{name:'instinct_recall',
        arguments:{q:query,k,project:reader.arm}}};
      const response = JSON.parse(run(engine, ['mcp','--store',bank], 0, JSON.stringify(request)+'\n').stdout.trim());
      assert.equal(response.id, 1);
      assert(response.result && !response.result.isError);
      const text = response.result.content.map(c => c.text).join('\n');
      assert.deepEqual([...text.matchAll(/^\[(in-[^\]]+)\]/gm)].map(m => m[1]), expected.map(e => e.id));
    }
  }
  console.log('Verified 42 decisions, 21 context packets, MCP handoffs, and project isolation through native probe and MCP.');
} finally {
  rmSync(scratch, {recursive:true, force:true});
}
