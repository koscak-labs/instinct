// Re-run the exact requests against the WebAssembly binary served by the public playground.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile } from 'node:fs/promises';

const [wasmPath, fixturePath, nativeReportPath] = process.argv.slice(2);
if (!nativeReportPath) throw Error('Usage: node verify-wasm.mjs playground.wasm cases.json native-report.json');
const fixture = await readFile(fixturePath);
const native = JSON.parse(await readFile(nativeReportPath, 'utf8'));
assert.equal(createHash('sha256').update(fixture).digest('hex'), native.fixture_sha256);
const { instance } = await WebAssembly.instantiate(await readFile(wasmPath), {});
const api = instance.exports;
const encoder = new TextEncoder();
const decoder = new TextDecoder();

function call(request) {
  const bytes = encoder.encode(JSON.stringify(request));
  const pointer = api.alloc(bytes.length);
  try {
    new Uint8Array(api.memory.buffer, pointer, bytes.length).set(bytes);
    const length = api.call(pointer, bytes.length);
    const response = JSON.parse(decoder.decode(new Uint8Array(api.memory.buffer, api.out_ptr(), length)));
    if (response.error) throw Error(response.error);
    return response.ok;
  } finally {
    api.release(pointer, bytes.length);
  }
}

const nativeRows = new Map(native.candidate.rows.map(row => [row.id, row.returned]));
for (const domain of JSON.parse(fixture).domains) {
  call({ op: 'reset' });
  const aliases = new Map();
  for (const [name, lesson] of Object.entries(domain.methods)) {
    const { id } = call({ op: 'bank', ...lesson });
    aliases.set(id, name);
  }
  for (const item of domain.cases) {
    const selected = call({ op: 'recall', q: item.query, k: 3 }).map(row => aliases.get(row.id)).sort();
    assert.deepEqual(selected, nativeRows.get(item.id), item.id);
    nativeRows.delete(item.id);
  }
}
assert.equal(nativeRows.size, 0);
console.log('Playground matched native decisions on all %d requests.', native.candidate.rows.length);
