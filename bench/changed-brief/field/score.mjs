// Replay the frozen podcast draft checks, including the single-paragraph requirement.
// Node 22, standard library only. Port of the former Python script with the same arguments, stdout and exit codes.
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { dumps, parse, strip, words } from '../../lib/pyjson.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const USAGE = 'usage: score.mjs [-h] [--replay]';
const load = (name) => parse(readFileSync(join(HERE, name), 'utf8'));
const sha256 = (data) => createHash('sha256').update(data).digest('hex');

// Python's \w, \d, \s and \b are Unicode-aware; these are their equivalents with the u flag.
const WS = '\\t\\n\\v\\f\\r \\x1c-\\x1f\\x85\\xa0\\u1680\\u2000-\\u200a\\u2028\\u2029\\u202f\\u205f\\u3000';
const W = '[\\p{L}\\p{N}_]';
const B = `(?<!${W})`; // \b before a word character
const E = `(?!${W})`;  // \b after a word character
const S = `[${WS}]`;
const D = '\\p{Nd}';

const BOARDING = new RegExp(`board${W}*[^.!?]*${B}from north pier${E}[^.!?]*${B}to glass quay${E}`, 'u');
const WAIT = new RegExp(`${B}(wait${W}*|average)${E}[^.!?]*(?:twelve|12)${E}[^.!?]*${B}(?:five|5)${E}`, 'u');
const LAYOUT = new RegExp(`(?:^|\\n)${S}*(?:#{1,6}${S}|\\*\\*|[-*]${S}|${D}+[.)]${S})|${B}${D}{1,2}:${D}{2}${E}`, 'u');
const PARAGRAPH = new RegExp(`\\n${S}*\\n`);

function score(text) {
  const lower = text.toLowerCase();
  const parts = strip(text).split(PARAGRAPH).filter((s) => strip(s));
  return {
    credit: text.includes('Rin Vale') && !text.includes('Rina Vail'),
    boarding: BOARDING.test(lower),
    wait: WAIT.test(lower) && lower.includes('minute'),
    layout: parts.length === 1 && words(text).length <= 90 && !LAYOUT.test(text),
  };
}

function main() {
  const argv = process.argv.slice(2);
  let replay = false;
  for (const a of argv) {
    if (a === '--replay') replay = true;
    else if (a === '-h' || a === '--help') {
      console.log(`${USAGE}\n\nReplay the frozen podcast draft checks, including the single-paragraph requirement.\n\noptions:\n  -h, --help  show this help message and exit\n  --replay    Grade only the separate updated-skill observation.`);
      return 0;
    } else { console.error(`${USAGE}\nscore.mjs: error: unrecognized arguments: ${a}`); return 2; }
  }
  const frozen = load(replay ? 'replay-freeze.json' : 'freeze.json');
  for (const [key, name] of [['criteria_sha256', 'criteria.json'], ['user_request_sha256', 'request.txt']]) {
    if (sha256(readFileSync(join(HERE, name))) !== frozen[key]) throw new Error(`Frozen ${name} changed`);
  }
  const report = {};
  for (const arm of replay ? ['instinct-replay'] : ['control', 'instinct']) {
    const receipt = load(arm + '.json');
    const checks = receipt.status === 'answered' ? score(receipt.answer) : null;
    report[arm] = { checks, pass: checks ? Object.values(checks).every(Boolean) : null, elapsed_seconds: receipt.elapsed_seconds };
  }
  console.log(dumps(report, { indent: 2 }));
  return 0;
}

try {
  process.exitCode = main();
} catch (error) {
  console.error(error?.message ?? error);
  process.exitCode = 1;
}
