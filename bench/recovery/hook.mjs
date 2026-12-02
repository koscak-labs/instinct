#!/usr/bin/env node
// UserPromptSubmit hook used by arms B, C and D. Node standard library only.
//   node hook.mjs <context-text-file> <fire-log-file>
// Appends one line to the fire log (so the driver can prove the hook fired exactly when expected)
// and returns the text as additionalContext.
import fs from 'node:fs';

const [textFile, logFile] = process.argv.slice(2);
let stdin = '';
process.stdin.on('data', (d) => { stdin += d; });
process.stdin.on('end', () => {
  let prompt = '';
  try { prompt = String(JSON.parse(stdin).prompt || ''); } catch { /* no payload */ }
  fs.appendFileSync(logFile, JSON.stringify({ at: new Date().toISOString(), prompt_head: prompt.slice(0, 60) }) + '\n');
  process.stdout.write(JSON.stringify({
    hookSpecificOutput: { hookEventName: 'UserPromptSubmit', additionalContext: fs.readFileSync(textFile, 'utf8').trim() },
  }) + '\n');
});
