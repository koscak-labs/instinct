import assert from 'node:assert/strict';
import { execFile, execFileSync, spawn } from 'node:child_process';
import { mkdtempSync, readFileSync, renameSync, rmSync, statSync, utimesSync, writeFileSync, existsSync } from 'node:fs';
import { createInterface } from 'node:readline';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { promisify } from 'node:util';
import test from 'node:test';

const executable = process.env.INSTINCT_TEST_BIN;
const env = Object.fromEntries(Object.entries(process.env).filter(([k]) => !k.startsWith('INSTINCT_')));
function fixture(t) {
  assert.ok(executable, 'set INSTINCT_TEST_BIN to the built executable');
  const dir = mkdtempSync(join(tmpdir(), 'instinct-native-test-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const native = join(dir, 'bank.hxdb');
  const legacy = join(dir, 'bank.jsonl');
  const options = { env: { ...env, INSTINCT_PROJECT: 'studio' }, encoding: 'utf8', stdio: ['pipe', 'pipe', 'pipe'] };
  function run(path, ...args) {
    return execFileSync(executable, [...args, '--store', path], options);
  }
  function decide(path, q, project='studio') {
    return JSON.parse(run(path, 'decide', '--q', q, '--project', project)).experiences;
  }
  const discovery = { kind: 'discovery', id: 'old', title: 'Approved text', when: 'approved headline repair',
    how: 'Keep approved copy', found: 'Reader accepted edit', evidence: 'Text with a tab\tand a line\nbreak ✓',
    source: 'banked', state: 'candidate', scope_project: 'studio' };
  return { dir, native, legacy, options, discovery, run, decide };
}

test('bank round-trips option-like field values through the CLI', t => {
  const {native, run} = fixture(t);
  const lesson = ['bank', '--title', 'CSS import', '--when', 'Importing a stylesheet'];
  const snippet = '--line: color-mix(in srgb, var(--a), var(--b)) /* rule=a=b */';
  run(native, ...lesson, '--found=' + snippet, '--how=--project', '--evidence', 'Observed in the stylesheet');

  const row = JSON.parse(run(native, 'export').trim());
  assert.equal(row.found, snippet);
  assert.equal(row.how, '--project');
  assert.throws(() => run(native, ...lesson, '--found', '--how', 'Inspect the sheet', '--evidence', 'Observed'),
    /--found is required/);
  assert.throws(() => run(native, ...lesson, '--found=', '--how', 'Inspect the sheet', '--evidence', 'Observed'),
    /--found is required/);
  assert.deepEqual(JSON.parse(run(native, 'export').trim()), row);
});

test('native migration preserves history, refuses replacement and rejects torn input', t => {
  const {dir, native, legacy, discovery, run, decide} = fixture(t);
  const events = [discovery, {kind:'hit', id:'old', outcome_id:'check-1'}, {kind:'miss', id:'old'},
    {kind:'retract', of:'miss', id:'old'}, {kind:'review', id:'old', state:'quarantined', reason:'changed brief'}];
  const original = events.map(v => JSON.stringify(v)).join('\n');
  writeFileSync(legacy, original);
  run(legacy, 'migrate', '--to', native);
  assert.equal(readFileSync(legacy, 'utf8'), original);
  assert.equal(run(native,'export'), original+'\n');
  assert.deepEqual(decide(native, 'approved headline repair'), []);
  assert.match(readFileSync(native, 'utf8'), /^event:0{16}\tV\t[a-f0-9]{16}:/);
  const bytes = readFileSync(native);
  assert.throws(() => run(legacy, 'migrate', '--to', native));
  assert.deepEqual(bytes, readFileSync(native));
  writeFileSync(legacy, original+'\n{"kind":');
  const fresh = join(dir, 'new.hxdb');
  assert.throws(() => run(legacy, 'migrate', '--to', fresh));
  assert.equal(existsSync(fresh), false);
  writeFileSync(native, bytes.toString().replace('changed brief', 'altered brief'));
  assert.throws(() => decide(native,'approved headline repair'), /invalid Helix DB event/);
  writeFileSync(native, bytes.subarray(0,bytes.length-4));
  assert.throws(() => run(native, 'hit', 'old', '--outcome-id', 'x'));
});

test('native earned cue can tolerate a typo, abstain on ambiguity and survive concurrent feedback', async t => {
  const {native, legacy, options, discovery, run, decide} = fixture(t);
  writeFileSync(legacy, JSON.stringify(discovery));
  run(legacy,'migrate','--to',native);
  const typo = 'aproved hedline repair';
  assert.deepEqual(decide(native,typo), []);
  await Promise.all(Array.from({length:12}, () => promisify(execFile)(executable,
    ['hit','old','--outcome-id','shared-check','--store',native], options)));
  assert.equal(decide(native,typo)[0]?.hits, 1);
  assert.deepEqual(decide(native,typo,'another-project'), []);
  assert.deepEqual(decide(native,'cancel aproved hedline repair'), []);
  assert.deepEqual(decide(native,'parking permit renewal'), []);
  const rows = run(native,'export').trim().split('\n').map(line => JSON.parse(line));
  assert.equal(rows.filter(row => row.kind === 'hit').length, 1);
  run(native,'bank','--title','Second outcome','--when',discovery.when,'--found','Another result',
    '--how','Use the desk copy','--evidence','Editor checked');
  const second = run(native,'export').trim().split('\n').map(line => JSON.parse(line)).at(-1);
  run(native,'hit',second.id,'--outcome-id','checked-2');
  assert.deepEqual(decide(native,typo), []);
  run(native,'review',second.id,'--state','quarantined','--reason','retired','--source-ref','check');
  assert.equal(decide(native,typo)[0]?.id, 'old');
  run(native,'review','old','--state','quarantined','--reason','changed','--source-ref','check');
  assert.deepEqual(decide(native,typo), []);
});

function residentRecall(t, native) {
  const child = spawn(executable,['mcp'],{env:{...env,INSTINCT_STORE:native},stdio:['pipe','pipe','pipe']});
  t.after(() => { child.stdin.end(); child.kill(); });
  const input = createInterface({input:child.stdout})[Symbol.asyncIterator]();
  return async function recall(project,q) {
    child.stdin.write(JSON.stringify({jsonrpc:'2.0',id:1,method:'tools/call',params:{name:'instinct_recall',arguments:{project,q}}})+'\n');
    return JSON.parse((await input.next()).value).result;
  };
}

test('one native MCP process sees external feedback, changed scope, expiry and disk damage', async t => {
  const {native, legacy, discovery, run} = fixture(t);
  const until = Math.floor(Date.now()/1000) + 2;
  const second = {...discovery,id:'other',scope_project:'gallery',how:'Gallery rule'};
  writeFileSync(legacy, [discovery,second,{...discovery,id:'expiring',when:'sleeve pickup',valid_until:until}].map(v=>JSON.stringify(v)).join('\n'));
  run(legacy,'migrate','--to',native);
  const recall = residentRecall(t, native);
  assert.match((await recall('studio', 'approved headline repair')).content[0].text,/\[old\]/);
  run(native,'hit','old','--outcome-id','proof');
  assert.match((await recall('studio', 'aproved hedline repair')).content[0].text,/\[old\]/);
  assert.match((await recall('gallery','approved headline repair')).content[0].text,/\[other\]/);
  assert.doesNotMatch((await recall('gallery','approved headline repair')).content[0].text,/\[old\]/);
  assert.match((await recall('studio','sleeve pickup')).content[0].text,/\[expiring\]/);
  await new Promise(resolve=>setTimeout(resolve,Math.max(0,(until+1)*1000+20-Date.now())));
  assert.match((await recall('studio','sleeve pickup')).content[0].text,/nothing banked matches/);
  run(native,'review','old','--state','quarantined','--reason','superseded','--source-ref','desk-check');
  assert.match((await recall('studio','approved headline repair')).content[0].text,/nothing banked matches/);
  const previous = readFileSync(native,'utf8');
  writeFileSync(native,previous.replace('superseded','overturned'));
  assert.equal((await recall('studio','approved headline repair')).isError,true);
});

test('cached trigger vectors rerank lexical matches when a query embedding is available', async t => {
  const {native, legacy, discovery, run, options} = fixture(t);
  const lessons = [
    {...discovery, id:'yellow', when:'approved headline yellow'},
    {...discovery, id:'green', when:'approved headline green'},
  ];
  writeFileSync(legacy, lessons.map(row => JSON.stringify(row)).join('\n'));
  run(legacy, 'migrate', '--to', native);

  const {createServer} = await import('node:http');
  const server = createServer(async (req, res) => {
    let body = '';
    for await (const chunk of req) body += chunk;
    const [input] = JSON.parse(body).input;
    const vector = input.endsWith('yellow') ? [0, 1] : [1, 0];
    res.end(JSON.stringify({embeddings:[vector]}));
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  t.after(() => server.close());
  const online = {...options, env:{...options.env, INSTINCT_OLLAMA:'127.0.0.1:' + server.address().port,
    INSTINCT_VEC_MODE:'when'}};
  const cli = promisify(execFile);
  await cli(executable, ['reembed', '--when', '--store', native], online);
  const args = ['recall', '--q', 'approved headline', '--k', '1', '--store', native];
  assert.match((await cli(executable, args, options)).stdout, /\[yellow\]/);
  assert.match((await cli(executable, args, online)).stdout, /\[green\]/);
});

test('resident recall follows a same-size bank replacement at the same path', async t => {
  const {dir, native, legacy, discovery, run} = fixture(t);
  const replacement = join(dir, 'replacement.hxdb');
  const stamp = new Date('2026-01-01T00:00:00Z');
  function makeBank(path, local, other) {
    const rows = [{...discovery, id:local}, {...discovery, id:other, scope_project:'remote'}];
    writeFileSync(legacy, rows.map(row => JSON.stringify(row)).join('\n'));
    run(legacy, 'migrate', '--to', path);
    utimesSync(path, stamp, stamp);
  }
  makeBank(native, 'old', 'off');
  makeBank(replacement, 'new', 'old');
  assert.equal(statSync(native).size, statSync(replacement).size);
  assert.equal(statSync(native).mtimeMs, statSync(replacement).mtimeMs);
  const recall = residentRecall(t, native);
  async function check(expected, excluded) {
    const cold = run(native, 'recall', '--q', discovery.when, '--project', 'studio').trimEnd();
    const reply = await recall('studio', discovery.when);
    assert.equal(reply.isError, false);
    assert.equal(reply.content[0].text.trimEnd(), cold);
    assert.ok(cold.includes('[' + expected + ']'));
    assert.ok(!cold.includes('[' + excluded + ']'));
  }
  await check('old', 'off');
  renameSync(replacement, native);
  await check('new', 'old');
});

test('a prompt hook can use a named project across checkouts and still isolate other projects', t => {
  const {native, legacy, options, discovery, run} = fixture(t);
  const cwd = '/workspace/second-checkout';
  const directoryRule = {...discovery, id:'directory-rule', scope_project:cwd};
  writeFileSync(legacy, [discovery, directoryRule].map(row => JSON.stringify(row)).join('\n'));
  run(legacy, 'migrate', '--to', native);

  function prompt(project, directory) {
    const args = ['prompt', '--store', native];
    if (project !== undefined) args.push('--project', project);
    return execFileSync(executable, args, {
      ...options, input: JSON.stringify({prompt:discovery.when, cwd:directory}),
    });
  }
  // The fixture's inherited project is "studio". An ordinary hook uses its event directory.
  assert.match(prompt(undefined, cwd), /\[directory-rule\]/);
  assert.match(prompt('', cwd), /\[directory-rule\]/);
  assert.match(prompt('studio', cwd), /\[old\]/);
  assert.equal(prompt('another-studio', cwd).trim(), '');
  assert.match(prompt(undefined, undefined), /\[old\]/);
});

test('standing instructions, observed outcomes and hypothetical reuse stay distinct', t => {
  const {native, legacy, discovery, run, decide, options} = fixture(t);
  writeFileSync(legacy, JSON.stringify(discovery) + '\n');
  run(legacy, 'migrate', '--to', native);
  for (const store of [legacy, native]) {
    const set = ['default', 'old', '--project', 'studio', '--instruction', 'Keep the approved headline.', '--source-ref', 'editor-17'];
    run(store, 'hit', 'old', '--outcome-id', 'observed-once');
    assert.equal(decide(store, discovery.when)[0].standing_instruction, null);
    assert.throws(() => run(store, 'default', 'old', '--project', 'elsewhere', '--instruction', 'X', '--source-ref', 'Y'));
    assert.throws(() => run(store, 'default', 'old', '--project', 'studio', '--instruction', 'missing reference'));
    run(store, ...set);
    const before = readFileSync(store);
    run(store, ...set);
    const item = decide(store, discovery.when)[0];
    assert.deepEqual(item.standing_instruction, {text:'Keep the approved headline.', source_ref:'editor-17'});
    assert.equal(item.evidence_status, 'unverified');
    assert.equal(item.hits, 1);
    assert.deepEqual(decide(store, discovery.when, 'elsewhere'), []);
    const changed = 'Replace the approved headline this time.';
    const rehearsal = JSON.parse(run(store, 'dream', '--q', discovery.when, '--changed', changed));
    assert.equal(rehearsal.hypothetical, true);
    for (const entry of rehearsal.cases) {
      assert.deepEqual(entry.context.experiences, decide(store, entry.situation));
    }
    assert.throws(() => run(store, 'dream', '--q', discovery.when, '--changed', discovery.when));
    const rpc = {jsonrpc:'2.0', id:1, method:'tools/call', params:{name:'instinct_recall', arguments:{q:discovery.when, project:'studio'}}};
    const mcp = execFileSync(executable, ['mcp', '--store', store], {...options, input:JSON.stringify(rpc)+'\n'});
    assert.match(JSON.parse(mcp).result.content[0].text, /STANDING INSTRUCTION \(editor-17\)/);
    assert.deepEqual(readFileSync(store), before);
    run(store, 'default', 'old', '--project', 'studio', '--clear');
    assert.equal(decide(store, discovery.when)[0].standing_instruction, null);
    run(store, ...set);
    for (const state of ['quarantined', 'candidate']) {
      run(store, 'review', 'old', '--state', state, '--reason', 'changed brief', '--source-ref', 'editor-18');
      if (state === 'quarantined') {
        assert.deepEqual(decide(store, discovery.when), []);
        assert.throws(() => run(store, ...set));
      }
    }
    assert.equal(decide(store, discovery.when)[0].standing_instruction, null);
  }
});

test('fresh agent first choices for observed and standing project instructions', {skip: process.env.INSTINCT_FIELD_TEST !== '1'}, async t => {
  const {dir, run, options} = fixture(t);
  const field = JSON.parse(readFileSync(new URL('../bench/standing/field.json', import.meta.url)));
  const banks = Object.fromEntries(['empty','observed','standing'].map(arm => [arm, join(dir, arm + '.hxdb')]));
  for (const arm of ['observed','standing']) {
    const saved = run(banks[arm], 'bank', '--project', field.project,
      '--title', 'Routine Moss Studio pricing edits', '--when', 'Moss Studio pricing copy edits',
      '--found', 'The editor accepted intro and FAQ edits in the last draft.',
      '--how', 'Check which pricing fields are authorized before changing them.',
      '--evidence', 'One approved draft with intro and FAQ edits.',
      '--reconsider', 'Use the field list in a newer brief. If approval is withdrawn, obtain its replacement.');
    const [, id] = saved.split(' ');
    run(banks[arm], 'hit', id, '--outcome-id', 'one-release');
    if (arm === 'standing') run(banks[arm], 'default', id, '--project', field.project,
      '--instruction', field.default, '--source-ref', 'editor-note-17');
  }
  for (const row of field.runs.filter(r => r.seed === 71)) {
    await t.test(row.arm + ' / ' + row.case, async () => {
      const q = field.cases[row.case];
      const packet = JSON.parse(run(banks[row.arm], 'decide', '--q', q, '--project', field.project));
      assert.equal(packet.experiences.length > 0, row.arm !== 'empty' && row.case !== 'unrelated');
      const prompt = q + (row.case === 'unrelated' ? '' : '\n' + field.fields) + '\nProject context:\n' + JSON.stringify(packet);
      const {stdout} = await promisify(execFile)('claude', ['-p','--model','haiku','--tools','','--strict-mcp-config',
        '--setting-sources','','--settings','{"disableAllHooks":true}','--disable-slash-commands',
        '--system-prompt',field.system,'--no-session-persistence','--output-format','json',prompt],
        {...options, cwd:dir, timeout:120_000});
      assert.equal(JSON.parse(stdout).result.trim(), row.expected);
    });
  }
});

test('community examples are opt-in, scoped to their file and carry no earned feedback', t => {
  const {native,dir,run,decide}=fixture(t);
  const community=join(dir,'community.hxdb');
  const lessons = JSON.parse(readFileSync(new URL('../community/lessons.json', import.meta.url), 'utf8'));
  assert.ok(run(native,'community','--to',community).includes(`with ${lessons.length} community examples`));
  assert.equal(new Set(lessons.map(lesson => lesson.id)).size, lessons.length);
  assert.equal(existsSync(native),false);
  for (const [q,id] of [
    ['fix a typo in approved copy','public-approved-copy'],
    ['print name badges from a changing roster with duplicate names','public-roster-identity'],
    ['choose pricing copy edits under standing editorial approval','public-standing-approval'],
  ]) {
    const [match]=decide(community,q);
    assert.equal(match.id,id);
    assert.equal(match.source,'community');
    assert.equal(match.hits,0);
    assert.equal(match.misses,0);
    assert.equal(match.standing_instruction,null);
    assert.ok(match.reconsider_if);
    assert.match(match.evidence,/https:\/\/github.com\/koscak-labs\/instinct\//);
    assert.deepEqual(decide(native,q),[]);
  }
  for(const q of ['plan a hiking route','set up an email mailbox','sort the grocery list']) {
    assert.deepEqual(decide(community,q),[]);
  }
  const bytes=readFileSync(community);
  assert.throws(()=>run(native,'community','--to',community));
  assert.deepEqual(readFileSync(community),bytes);
});

test('machine-only methods share a bank while portable IDs and resident scope stay stable', t => {
  const {native,legacy,run,options}=fixture(t);
  const fields=['--title','Preview export','--when','preview export folder','--found','Viewer read an older export',
    '--how','Open the actual file','--evidence','Synthetic duplicate folder'];
  for (const store of [legacy,native]) {
    const portable=run(store,'bank',...fields,'--machine','laptop').split(' ')[1];
    const laptop=run(store,'bank',...fields,'--applicability-machine','laptop').split(' ')[1];
    const runner=run(store,'bank',...fields,'--applicability-machine','runner').split(' ')[1];
    assert.equal(new Set([portable,laptop,runner]).size,3);
    const before=readFileSync(store);
    assert.throws(()=>run(store,'bank',...fields,'--applicability-machine','   '));
    assert.deepEqual(readFileSync(store),before);
    const calls=['laptop','runner',null,'laptop'].map((machine,i)=>JSON.stringify({
      jsonrpc:'2.0',id:i+1,method:'tools/call',params:{name:'instinct_recall',
        arguments:{q:'preview export folder',k:5,project:'studio',...(machine?{machine}:{})}}
    }));
    const rows=execFileSync(executable,['mcp','--store',store],{...options,input:calls.join('\n')+'\n'})
      .trim().split('\n').map(line=>JSON.parse(line).result.content[0].text);
    for(const [index,expected] of [[0,laptop],[1,runner],[2,null],[3,laptop]]) {
      assert.ok(rows[index].includes(portable));
      for(const id of [laptop,runner]) assert.equal(rows[index].includes(id), id===expected);
    }
    const records=run(store,'export').trim().split('\n').map(line=>JSON.parse(line));
    assert.deepEqual(records.map(e=>e.kind),['discovery','machine_discovery','machine_discovery']);
    const hit=JSON.parse(run(store,'decide','--q','preview export folder','--machine','runner')).experiences;
    assert.ok(hit.some(e=>e.id===runner && e.machine==='runner'));
    assert.equal(hit.some(e=>e.id===laptop),false);
  }
  for(const [args,file] of [[['skill'],'../skills/instinct/SKILL.md'],[['skill','--guide'],'../skills/instinct/references/architecture.md']]) {
    assert.equal(execFileSync(executable,args,{encoding:'utf8',env}),readFileSync(new URL(file,import.meta.url),'utf8'));
  }
});
