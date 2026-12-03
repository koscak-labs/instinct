// Mock Responses API for codex exec: MODE=cell answers with a code-mode exec cell, MODE=fn with a plain exec_command call.
import http from 'node:http'; import fs from 'node:fs';
const MODE = process.env.MODE, PORT = +process.env.PORT, LOG = process.env.LOG;
const sse = (res, evs) => { res.writeHead(200, { 'content-type': 'text/event-stream', 'cache-control': 'no-cache' });
  for (const e of evs) res.write(`event: ${e.type}\ndata: ${JSON.stringify(e)}\n\n`); res.end(); };
const done = id => ({ type: 'response.completed', response: { id, usage: { input_tokens: 1, input_tokens_details: null, output_tokens: 1, output_tokens_details: null, total_tokens: 2 } } });
http.createServer((req, res) => { let body = '';
  req.on('data', d => body += d); req.on('end', () => {
    fs.appendFileSync(LOG, `${req.method} ${req.url} ${body.length}\n`);
    if (!req.url.includes('/responses')) { res.writeHead(404); return res.end('{}'); }
    let j = {}; try { j = JSON.parse(body); } catch {}
    const input = JSON.stringify(j.input || []);
    const hasOut = input.includes('custom_tool_call_output') || input.includes('function_call_output');
    fs.appendFileSync(LOG, `  tools=${(j.tools||[]).map(t=>t.name||t.type).join(',')} hasOut=${hasOut}\n`);
    const id = 'resp_' + Date.now();
    if (hasOut) return sse(res, [{ type: 'response.created', response: { id } },
      { type: 'response.output_item.done', item: { type: 'message', role: 'assistant', content: [{ type: 'output_text', text: 'done' }] } }, done(id)]);
    const item = MODE === 'cell'
      ? { type: 'custom_tool_call', call_id: 'call_probe1', name: 'exec', input: process.env.CELL || 'const r = await tools.exec_command({cmd: "echo HOOKPROBE_CELL", workdir: "/tmp"}); text(r.output)' }
      : { type: 'function_call', call_id: 'call_probe1', name: 'exec_command', arguments: JSON.stringify({ cmd: 'echo HOOKPROBE_FN', workdir: '/tmp' }) };
    sse(res, [{ type: 'response.created', response: { id } }, { type: 'response.output_item.done', item }, done(id)]);
  }); }).listen(PORT, '127.0.0.1', () => fs.appendFileSync(LOG, 'listening\n'));
