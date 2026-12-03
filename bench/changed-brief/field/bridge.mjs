// Log only method-selection evidence while forwarding stdio MCP to a real Instinct executable.
// Node 22, standard library only. Port of the former Python script: `node bridge.mjs NATIVE BANK TRACE`.
import { spawn } from 'node:child_process';
import { appendFileSync } from 'node:fs';
import { PyFloat, dumps, parse } from '../../lib/pyjson.mjs';

const [native, bank, trace, ...extra] = process.argv.slice(2);
const traceDefaults = extra.length === 1 && extra[0] === '--trace-defaults';
if (trace === undefined || (extra.length && !traceDefaults)) {
  console.error('usage: bridge.mjs NATIVE BANK TRACE');
  process.exit(1);
}

const service = spawn(native, ['mcp', '--store', bank], { stdio: ['pipe', 'pipe', 'inherit'] });
service.stdin.on('error', () => {});
service.on('error', (error) => { console.error(error.message); process.exit(1); });
const pending = new Map();
// A JSON-RPC id keeps its type: 1 and "1" are different keys.
const idKey = (id) => (id === undefined ? 'null' : typeof id === 'bigint' ? `n${id}` : JSON.stringify(id instanceof PyFloat ? id.value : id));
const get = (o, k, fallback) => (o !== null && typeof o === 'object' && Object.hasOwn(o, k) ? o[k] : fallback);

// One JSON object per line, appended as it happens.
const append = (event) => appendFileSync(trace, dumps(event, { ensureAscii: false }) + '\n');

// Split a byte stream into lines, keeping each line's bytes (including the newline) exactly as received.
function lines(stream, onLine, onEnd) {
  let rest = Buffer.alloc(0);
  stream.on('data', (chunk) => {
    rest = Buffer.concat([rest, chunk]);
    let at;
    while ((at = rest.indexOf(0x0a)) >= 0) {
      onLine(rest.subarray(0, at + 1));
      rest = rest.subarray(at + 1);
    }
  });
  stream.on('end', () => { if (rest.length) onLine(rest); onEnd(); });
}

lines(process.stdin, (line) => {
  const doc = parse(line.toString('utf8'));
  const method = doc.method;
  if (Object.hasOwn(doc, 'id')) {
    const params = doc.params ?? {};
    const name = method === 'tools/call' ? params.name : method;
    pending.set(idKey(doc.id), name);
    if (method === 'tools/call') {
      const args = params.arguments ?? {};
      const allowed = {};
      for (const k of ['q', 'k', 'id', 'paid_off', 'note']) if (Object.hasOwn(args, k)) allowed[k] = args[k];
      append({ event: 'host_called', tool: name, arguments: allowed });
    }
  }
  service.stdin.write(line);
}, () => service.stdin.end());

// re.search(r'^  LABEL: (.+)$', block, re.M) with Python's line rules: only \n ends a line.
const field = (label, block) => new RegExp(`(?<![^\\n])  ${label}: ([^\\n]+)(?![^\\n])`).exec(block)?.[1];

lines(service.stdout, (line) => {
  const doc = parse(line.toString('utf8'));
  const key = idKey(doc.id);
  const name = pending.get(key);
  pending.delete(key);
  const result = doc.result ?? {};
  if (name === 'initialize') {
    append({ event: 'server_initialized', instructions: get(result, 'instructions', '') });
  } else if (name === 'tools/list') {
    append({ event: 'tools_listed', tools: (result.tools ?? []).map((x) => x.name) });
  } else if (name === 'instinct_recall') {
    const reply = (result.content ?? []).filter((x) => x.type === 'text').map((x) => x.text).join('\n');
    const proposed = [];
    for (const block of reply.split(/\n\n(?=\[)/)) {
      const how = field('HOW', block);
      const when = field('WHEN', block);
      if (how !== undefined && when !== undefined) {
        const method = { when, method: how };
        if (traceDefaults) method.standing = block.match(/^  STANDING INSTRUCTION \(.*?\): (.+)$/m)?.[1] ?? null;
        proposed.push(method);
      }
    }
    append({ event: 'recall_returned', methods: proposed, error: get(result, 'isError', false) });
  } else if (typeof name === 'string' && name.startsWith('instinct_')) {
    append({ event: 'tool_returned', tool: name, error: get(result, 'isError', false) });
  }
  process.stdout.write(line);
}, () => process.stdout.write('', () => process.exit(0)));
