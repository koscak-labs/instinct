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

// These are historical journal operations. Migration must preserve their rows while
// reconstructing the evidence available to each *currently active* lesson.
function consolidatedBank(t, members, history) {
  const bank = fixture(t);
  const lessons = members.map(({id, ...metadata}) => ({
    ...bank.discovery, id, ...metadata,
  }));
  writeFileSync(bank.legacy, [...lessons, ...history].map(row => JSON.stringify(row)).join('\n') + '\n');
  bank.run(bank.legacy, 'migrate', '--to', bank.native);
  function counts(id, store = bank.native) {
    const row = bank.decide(store, bank.discovery.when).find(lesson => lesson.id === id);
    assert.ok(row, 'expected a recalled lesson with id ' + id);
    return [row.hits, row.misses];
  }
  return {...bank, counts};
}

test('consolidation counts a shared outcome once after migration and concurrent canonical retries', async t => {
  const bank = consolidatedBank(t, [{id:'first'}, {id:'second'}, {id:'canonical'}], [
    {kind:'hit', id:'first', outcome_id:'reader-accepted'},
    {kind:'hit', id:'second', outcome_id:'reader-accepted'},
    {kind:'supersede', id:'first', by:'canonical'},
    {kind:'supersede', id:'second', by:'canonical'},
  ]);
  assert.deepEqual(bank.counts('canonical'), [1, 0], 'one observed result in the native store');
  assert.deepEqual(bank.counts('canonical', bank.legacy), [1, 0], 'the historical store agrees');
  assert.doesNotMatch(bank.run(bank.native, 'instincts'), /\[canonical ·/);
  const history = bank.run(bank.native, 'export');
  const cli = promisify(execFile);
  await Promise.all(Array.from({length: 8}, () => cli(executable,
    ['hit', 'canonical', '--outcome-id', 'reader-accepted', '--store', bank.native], bank.options)));
  assert.deepEqual(bank.counts('canonical'), [1, 0]);
  assert.equal(bank.run(bank.native, 'export'), history, 'an acknowledged retry appends nothing');
  assert.throws(() => bank.run(bank.native, 'miss', 'canonical', '--outcome-id', 'reader-accepted'));
  assert.equal(bank.run(bank.native, 'export'), history, 'a conflicting retry appends nothing');

  bank.run(bank.native, 'hit', 'canonical', '--outcome-id', 'second-reader-accepted');
  assert.deepEqual(bank.counts('canonical'), [2, 0]);
  assert.match(bank.run(bank.native, 'instincts'), /\[canonical · 2 hits/);
});

test('consolidation traverses a chain once in either edge order and unsupersede restores its contribution', t => {
  for (const downstreamFirst of [true, false]) {
    const upstream = {kind:'supersede', id:'leaf', by:'middle'};
    const downstream = {kind:'supersede', id:'middle', by:'canonical'};
    const edges = downstreamFirst ? [downstream, upstream, upstream] : [upstream, upstream, downstream];
    const bank = consolidatedBank(t, [{id:'leaf'}, {id:'middle'}, {id:'canonical'}], [
      {kind:'hit', id:'leaf'},  // Older receipts without outcome IDs still count once per row.
      {kind:'miss', id:'middle', outcome_id:'editor-declined'},
      ...edges,
    ]);
    assert.deepEqual(bank.counts('canonical'), [1, 1], 'each member contributes exactly once');
    bank.run(bank.native, 'unsupersede', 'middle');
    bank.run(bank.native, 'unsupersede', 'middle');
    assert.deepEqual(bank.counts('canonical'), [0, 0], 'old aggregate is not copied into the canonical lesson');
    assert.deepEqual(bank.counts('middle'), [1, 1], 'the restored branch owns its observations');
    assert.equal(bank.run(bank.native, 'instincts').trim(), '');
  }
});

test('consolidation keeps disputed verdicts neutral and dates a shared outcome to its earliest live receipt', t => {
  const hour = 3600;
  const now = Math.floor(Date.now() / 1000);
  const old = now - 10 * 24 * hour;
  const recent = now - hour;
  const bank = consolidatedBank(t, [{id:'first'}, {id:'second'}, {id:'third'}, {id:'canonical'}], [
    {kind:'hit', id:'first', outcome_id:'same-approval', ts:old},
    {kind:'hit', id:'second', outcome_id:'same-approval', ts:recent},
    {kind:'hit', id:'third', outcome_id:'same-approval', ts:recent},
    {kind:'retract', of:'hit', id:'third', ts:recent},
    {kind:'hit', id:'first', outcome_id:'disputed-review', ts:recent},
    {kind:'miss', id:'second', outcome_id:'disputed-review', ts:recent},
    ...['first','second','third'].map(id => ({kind:'supersede', id, by:'canonical'})),
  ]);
  const report = since => JSON.parse(bank.run(bank.native, 'eval', '--since', since, '--json'));
  function assertPaid(since, expected) {
    const {paid_off, misled} = report(since);
    assert.deepEqual(paid_off.map(row => [row.id, row.hits, row.misses, row.proven]), expected);
    assert.deepEqual(misled, [], 'a disputed report is not a recorded failure');
  }
  assert.deepEqual(bank.counts('canonical'), [1, 0], 'another origin still supports the approval');
  assertPaid('7d', []);
  assertPaid('all', [['canonical', 1, 0, false]]);
  bank.run(bank.native, 'hit', 'canonical', '--outcome-id', 'independent-approval');
  assertPaid('7d', [['canonical', 1, 0, true]]);
  assertPaid('all', [['canonical', 2, 0, true]]);
  assert.deepEqual(bank.counts('canonical'), [2, 0]);
});

test('a cycle, a missing target and two incompatible targets cannot earn a surviving lesson credit', async t => {
  const members = ['first', 'peer', 'dangling', 'ambiguous', 'left', 'right'].map(id => ({id}));
  const bank = consolidatedBank(t, members, [
    ...['first','peer','dangling','ambiguous'].map(id => ({kind:'hit', id, outcome_id:'approval-' + id})),
    {kind:'supersede', id:'first', by:'peer'},
    {kind:'supersede', id:'peer', by:'first'},
    {kind:'supersede', id:'dangling', by:'unavailable'},
    {kind:'supersede', id:'ambiguous', by:'left'},
    {kind:'supersede', id:'ambiguous', by:'right'},
  ]);
  assert.deepEqual(bank.counts('left'), [0, 0]);
  assert.deepEqual(bank.counts('right'), [0, 0]);
  bank.run(bank.native, 'unsupersede', 'ambiguous');
  assert.deepEqual(bank.counts('ambiguous'), [1, 0]);
  bank.run(bank.native, 'unsupersede', 'peer');
  assert.deepEqual(bank.counts('peer'), [2, 0]);

  const recall = residentRecall(t, bank.native);
  const first = await recall('studio', bank.discovery.when);
  assert.match(first.content[0].text, /\[peer\][^\n]*2 hit/);
  bank.run(bank.native, 'unsupersede', 'first');
  const second = await recall('studio', bank.discovery.when);
  assert.match(second.content[0].text, /\[peer\][^\n]*1 hit/);
});

for (const [label, donorMetadata, review] of [
  ['another project', {scope_project:'other-studio'}, []],
  ['a separate persona', {scope_persona:'other-persona'}, []],
  ['a harness-specific method', {scope_harness:'other-harness'}, []],
  ['a version-specific method', {scope_version:'other-version'}, []],
  ['a machine-specific method', {kind:'machine_discovery', scope_machine:'other-machine'}, []],
  ['a quarantined lesson', {}, [{kind:'review', id:'donor', state:'quarantined', reason:'retired method'}]],
]) {
  test('consolidation cannot promote a canonical lesson using evidence from ' + label, t => {
    const bank = consolidatedBank(t, [{id:'donor', ...donorMetadata}, {id:'canonical'}], [
      {kind:'hit', id:'donor', outcome_id:'accept-1'},
      {kind:'hit', id:'donor', outcome_id:'accept-2'},
      {kind:'supersede', id:'donor', by:'canonical'},
      ...review,
    ]);
    assert.deepEqual(bank.counts('canonical'), [0, 0]);
    assert.doesNotMatch(bank.run(bank.native, 'instincts'), /\[canonical ·/);
  });
}

function residentRecall(t, native) {
  const child = spawn(executable,['mcp'],{env:{...env,INSTINCT_STORE:native},stdio:['pipe','pipe','pipe']});
  t.after(() => { child.stdin.end(); child.kill(); });
  const input = createInterface({input:child.stdout})[Symbol.asyncIterator]();
  return async function recall(project,q) {
    child.stdin.write(JSON.stringify({jsonrpc:'2.0',id:1,method:'tools/call',params:{name:'instinct_recall',arguments:{project,q}}})+'\n');
    return JSON.parse((await input.next()).value).result;
  };
}

function checkSelection(t, bank) {
  const {native, run, decide} = bank;
  const recall = residentRecall(t, native);
  const renderedIds = text => Array.from(text.matchAll(/^\[([^\]]+)\]/gm), match => match[1]).sort();
  return async function check(query, ids, label = query) {
    const expected = [...ids].sort();
    assert.deepEqual(decide(native, query).map(item => item.id).sort(), expected, label + ' decide');
    assert.deepEqual(renderedIds(run(native, 'recall', '--q', query)), expected, label + ' recall');
    const reply = await recall('studio', query);
    assert.equal(reply.isError, false);
    assert.deepEqual(renderedIds(reply.content[0].text), expected, label + ' warm MCP');
  };
}

test('a current exclusion also applies to a warm MCP lookup and the next request can use the format', async t => {
  const {native, run} = fixture(t);
  const title = 'Invoice attachment format';
  run(native, 'bank', '--title', title, '--when', 'Prepare the invoice packet for delivery',
    '--how', 'Render the invoice as a PDF attachment.', '--found', 'Accounting accepted it.',
    '--evidence', 'Synthetic delivery receipt.');
  const recall = residentRecall(t, native);
  const situation = 'Prepare the invoice packet for delivery.';
  const lookup = async q => (await recall('studio', q)).content[0].text;
  assert.match(await lookup(situation), /Render the invoice as a PDF/);
  assert.doesNotMatch(await lookup(situation + ' Do not render a PDF.'), /Render the invoice as a PDF/);
  assert.match(await lookup(situation + ' The invoice arrived without a PDF.'), /Render the invoice as a PDF/);
  assert.match(await lookup(situation), /Render the invoice as a PDF/);
});

test('cold CLI and resident MCP agree on changes, quoted requests and the next ordinary brief', async t => {
  const {domains} = JSON.parse(readFileSync(
    new URL('../bench/changed-brief/holdout/confirmation/cases.json', import.meta.url), 'utf8'));
  for (const domain of domains) {
    await t.test(domain.domain, async t => {
      const bank = fixture(t);
      const {native, run} = bank;
      const ids = new Map();
      for (const [name, lesson] of Object.entries(domain.methods)) {
        const fields = Object.entries(lesson).flatMap(([field, value]) => ['--' + field, value]);
        const saved = run(native, 'bank', ...fields);
        ids.set(name, saved.split(' ')[1]);
      }
      const before = readFileSync(native);
      const check = checkSelection(t, bank);
      const ordinary = domain.cases.find(row => row.type === 'usual');
      for (const row of [...domain.cases, ordinary]) {
        await check(row.query, row.expect.map(name => ids.get(name)), row.id);
      }
      assert.deepEqual(readFileSync(native), before);
    });
  }
});

test('text operations can use their own methods and preserve a separate archive lookup', async t => {
  const store = fixture(t);
  const check = checkSelection(t, store);
  const bank = (title, when, how) => store.run(store.native, 'bank', '--title', title, '--when', when, '--how', how,
    '--found', 'The reader accepted the result.', '--evidence', 'Synthetic desk receipt.').split(' ')[1];
  // The archivist has a special lookup procedure for this exact historical label.
  const log = bank('Find old gauge records', 'pressure drift',
    'Search the archived logs for the exact label and check the paper index for older entries.');
  for (const [query, expected] of [
    ['Search the archived logs for pressure drift.', [log]],
    ['Translate “pressure drift” into French.', []],
    ['Count the words and letters in “pressure drift”.', []],
    ['Translate “pressure drift” into French. Then search the archived logs for pressure drift.', [log]],
  ]) await check(query, expected);

  const proof = bank('Proofread a volunteer notice', 'proofread a volunteer notice',
    'Correct spelling against the approved notice and preserve the original event details.');
  const hall = bank('Reserve the event hall', 'reserve the event hall',
    'Check the room calendar before reserving the hall.');
  const glossary = bank('Field guide glossary', 'define field guide glossary terms',
    'Use the approved plain-language definition and expand abbreviations on first use.');
  const draft = 'Proofread this volunteer notice: “reserve the event hall”.';
  for (const [query, expected] of [
    [draft, [proof]],
    [draft + ' Then search the archived logs for pressure drift.', [proof, log]],
    ['Define “pressure drift” in the field guide glossary.', [glossary]],
    ['Reserve the event hall.', [hall]],
  ]) await check(query, expected);
});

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

async function embeddingServer(t, vectorFor) {
  const {createServer} = await import('node:http');
  const server = createServer(async (req, res) => {
    let body = '';
    for await (const chunk of req) body += chunk;
    const [input] = JSON.parse(body).input;
    res.end(JSON.stringify({embeddings:[vectorFor(input)]}));
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  t.after(() => server.close());
  return '127.0.0.1:' + server.address().port;
}

test('cached trigger vectors rerank lexical matches when a query embedding is available', async t => {
  const {native, legacy, discovery, run, options} = fixture(t);
  const lessons = [
    {...discovery, id:'yellow', when:'approved headline yellow'},
    {...discovery, id:'green', when:'approved headline green'},
  ];
  writeFileSync(legacy, lessons.map(row => JSON.stringify(row)).join('\n'));
  run(legacy, 'migrate', '--to', native);

  const address = await embeddingServer(t, input => input.endsWith('yellow') ? [0, 1] : [1, 0]);
  const online = {...options, env:{...options.env, INSTINCT_OLLAMA:address, INSTINCT_VEC_MODE:'when'}};
  const cli = promisify(execFile);
  await cli(executable, ['reembed', '--when', '--store', native], online);
  const args = ['recall', '--q', 'approved headline', '--k', '1', '--store', native];
  assert.match((await cli(executable, args, options)).stdout, /\[yellow\]/);
  assert.match((await cli(executable, args, online)).stdout, /\[green\]/);
});

test('earned typo fallback withholds a declined method and keeps a compatible one', t => {
  const {dir, run, decide} = fixture(t);
  const query = 'No visitor badge.';
  // A prior reception note misspelled the cue. Neither bank can match the corrected query lexically.
  for (const [label, how, shouldReturn] of [
    ['print', 'Add a visitor badge to the welcome packet.', false],
    ['register', 'Record the guest in the visitor register.', true],
  ]) {
    const store = join(dir, label + '.hxdb');
    const saved = run(store, 'bank', '--title', 'Guest registration', '--when', 'No visittor badge',
      '--how', how, '--found', 'The desk needed a way to check in guests.', '--evidence', 'Synthetic desk receipt.');
    const id = saved.split(' ')[1];
    assert.deepEqual(decide(store, query), []);
    run(store, 'hit', id, '--outcome-id', 'desk-check');
    assert.deepEqual(decide(store, query).map(item => item.id), shouldReturn ? [id] : [], label);
  }
});

test('a perfect semantic match cannot re-offer an output declined for this request', async t => {
  const {native, legacy, discovery, run, decide, options} = fixture(t);
  const lesson = {...discovery, id:'badge', title:'Front desk check-in', when:'visitor arrival',
    how:'Add a visitor badge to the welcome packet.', embedding:[1, 0]};
  writeFileSync(legacy, JSON.stringify(lesson));
  run(legacy, 'migrate', '--to', native);
  run(native, 'hit', lesson.id, '--outcome-id', 'visitor-check');
  const before = readFileSync(native);

  const usual = 'Get our welcome folders ready.';
  assert.deepEqual(decide(native, usual), []);
  const queries = [];
  const address = await embeddingServer(t, input => {
    queries.push(input);
    return /welcome folders|visitor arrival/i.test(input) ? [1, 0] : [0, 1];
  });
  const online = {...options, env:{...options.env, INSTINCT_OLLAMA:address}};
  const cli = promisify(execFile);
  async function semanticIds(query) {
    const {stdout} = await cli(executable, ['decide', '--store', native, '--q', query], online);
    return JSON.parse(stdout).experiences.map(item => item.id);
  }

  assert.deepEqual(await semanticIds(usual), [lesson.id]);
  const exception = usual + ' Leave the visitor badge off this time.';
  assert.deepEqual(await semanticIds(exception), []);
  const discuss = 'Is the wording “visitor arrival” too bossy for a sign? Give me a gentler way to ask.';
  assert.deepEqual(await semanticIds(discuss), []);
  assert.ok(queries.every(input => !input.includes('visitor arrival')), 'quoted text never reaches the embedder');
  assert.deepEqual(await semanticIds(usual), [lesson.id]);
  assert.ok(queries.some(input => input.includes('welcome folders')), 'queried the local embedding model');
  assert.deepEqual(readFileSync(native), before);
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

test('prompt hook leads with an explicit project default and keeps its limits', t => {
  const {native, run, options} = fixture(t);
  const task = 'Draft the Juniper proof approval email subject';
  const instruction = 'Use the subject Proof check / Iris 74.';
  const exception = 'The editor asks for another subject.';
  const saved = run(native, 'bank', '--project', 'studio', '--title', 'Juniper proof approval',
    '--when', task, '--how', 'Use the previously approved subject.',
    '--found', 'The desk filters subject lines.', '--evidence', 'A previous order', '--reconsider', exception);
  const id = saved.split(/\s+/)[1];
  function prompt(project, text=task, extra={}) {
    return execFileSync(executable, ['prompt', '--project', project, '--store', native],
      {...options, input:JSON.stringify({prompt:text, ...extra})}).trim();
  }
  assert.match(prompt('studio'), /candidate, check original evidence/);
  run(native, 'default', id, '--project', 'studio', '--instruction', instruction, '--source-ref', 'desk brief');
  const packet = prompt('studio');
  assert.equal(packet.split('\n')[0], `Project default [${id}] (desk brief): ${instruction}`);
  for (const text of [task, exception, 'current request takes precedence', 'Prior method', 'candidate, check original evidence'])
    assert.ok(packet.includes(text), text);
  assert.equal(prompt('studio', 'How many minutes in an hour?'), '');
  assert.equal(prompt('a different desk'), '');
  const cline = JSON.parse(prompt('studio', task, {hookName:'UserPromptSubmit', userPromptSubmit:{prompt:task}}));
  assert.equal(cline.contextModification, packet);
  run(native, 'default', id, '--project', 'studio', '--clear');
  assert.doesNotMatch(prompt('studio'), /Project default|Iris 74/);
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

test('MCP can record and clear an explicit default only for its eligible project lesson', t => {
  const {native, run, options} = fixture(t);
  const known = run(native, 'bank','--project','desk','--title','Approval email subject',
    '--when','draft approval email','--found','Editor supplied a convention','--how','Use Iris','--evidence','Desk brief');
  const id = known.split(/\s+/)[1];
  const set = {id, project:'desk', instruction:'Use Iris for every approval email.', source_ref:'desk brief'};
  const calls = [
    ['instinct_recall',{q:'draft approval email',project:'desk'}],
    ['instinct_default',{...set,project:'another-desk'}],
    ['instinct_default',{...set,source_ref:''}],
    ['instinct_default',set],
    ['instinct_recall',{q:'draft approval email',project:'desk'}],
    ['instinct_default',{id,project:'desk',clear:'yes'}],
    ['instinct_default',{id,project:'desk',clear:true}],
    ['instinct_recall',{q:'draft approval email',project:'desk'}],
  ];
  const input = calls.map(([name,args],id) => JSON.stringify({jsonrpc:'2.0',id,method:'tools/call',params:{name,arguments:args}})).join('\n')+'\n';
  const lines = execFileSync(executable,['mcp','--store',native],{...options,input}).trim().split('\n').map(s=>JSON.parse(s).result);
  assert.deepEqual(lines.map(x=>Boolean(x.isError)),[false,true,true,false,false,true,false,false]);
  assert.doesNotMatch(lines[0].content[0].text,/STANDING INSTRUCTION/);
  assert.match(lines[4].content[0].text,/STANDING INSTRUCTION \(desk brief\): Use Iris/);
  assert.doesNotMatch(lines[7].content[0].text,/STANDING INSTRUCTION/);
});
