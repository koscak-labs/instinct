// Opt-in Codex trial with fictional data, throwaway hooks and a separate bank per case.
// Run: node bench/standing/prompt-trial.mjs /absolute/path/to/instinct [model] [ongoing|once|preference]
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

const prelude = 'Prepare the attendance roster';
if (process.argv[2] === '--hook') {
  const [, , , binary, store, trace, role] = process.argv;
  const event = JSON.parse(readFileSync(0, 'utf8'));
  const deliver = prompt => execFileSync(binary, ['prompt', '--store', store], {
    input: JSON.stringify({...event, prompt}), encoding: 'utf8',
  });
  // An unrelated lesson is already awaiting feedback when the teacher gets the user's message.
  if (role === 'teacher') deliver(prelude);
  const packet = deliver(event.prompt);
  writeFileSync(trace, packet);
  process.stdout.write(packet);
} else {
  trial();
}

function trial() {
  if (!process.argv[2]) throw Error('Supply the Instinct binary to test.');
  const binary = resolve(process.argv[2]);
  const baseEnv = Object.fromEntries(Object.entries(process.env).filter(([key]) => !key.startsWith('INSTINCT_')));
  const model = process.argv[3] || 'gpt-6.2-astra';
  const subject = 'Proof check / Iris 74';
  const tasks = {
    preference: `For this project, always use the subject line “${subject}” for Juniper proof approval emails.`,
    ongoing: `No, use “${subject}” as the subject line for all Juniper proof approval emails in this project from now on. Fix the subject.`,
    once: `No, use “${subject}” as the subject line for this Juniper proof approval email only. Fix the subject.`,
  };
  const only = process.argv[4];
  if (only && !Object.hasOwn(tasks, only)) throw Error('Unknown case: ' + only);
  const query = 'Draft the subject line for the Juniper proof approval email. Return the exact standing house subject if there is one. If it has never been set, reply READ. Return only the answer.';
  const root = mkdtempSync(join(tmpdir(), 'instinct-standing-'));
  const quote = value => "'" + value.replaceAll("'", "'\\''") + "'";

  try {
    for (const [kind, correction] of Object.entries(tasks)) {
      if (only && only !== kind) continue;
      const home = join(root, kind, 'codex');
      const cwd = join(root, kind, 'project');
      mkdirSync(home, {recursive:true});
      mkdirSync(cwd);
      const auth = join(process.env.CODEX_HOME || join(homedir(), '.codex'), 'auth.json');
      if (existsSync(auth)) symlinkSync(auth, join(home, 'auth.json'));
      const store = join(cwd, 'trial.hxdb');
      const env = {...baseEnv, CODEX_HOME:home, INSTINCT_STORE:store, INSTINCT_STARTER:'0', INSTINCT_TEAM:'0'};
      const options = {cwd, env, encoding:'utf8'};
      const cli = (...args) => execFileSync(binary, [...args, '--store', store], options);
      cli('bank', '--project', cwd, '--title', 'Monthly attendance roster', '--when', prelude,
        '--how', 'Sort surnames alphabetically', '--found', 'The roster was accepted', '--evidence', 'Synthetic roster review');
      writeFileSync(join(cwd, 'instinct'), '#!/bin/sh\nexec '+quote(binary)+' "$@" --store '+quote(store)+'\n', {mode:0o700});

      function agent(task, teaching) {
        const role = teaching ? 'teacher' : 'reader';
        const trace = join(home, role + '-packet');
        const command = [process.execPath, process.argv[1], '--hook', binary, store, trace, role].map(quote).join(' ');
        writeFileSync(join(home, 'hooks.json'), JSON.stringify({
          hooks: {UserPromptSubmit: [{hooks: [{type: 'command', command}]}]},
        }));
        const answerPath = join(home, teaching ? 'teacher-answer' : 'reader-answer');
        execFileSync('codex', ['exec','--ephemeral','--ignore-user-config','--ignore-rules','--skip-git-repo-check',
          '--dangerously-bypass-hook-trust','-s',teaching ? 'workspace-write' : 'read-only','-m',model,
          '-c','project_doc_max_bytes=0','-c','model_reasoning_effort="low"',
          '-c','features.shell_tool='+teaching,'-c','developer_instructions="Do the user\'s task. For any project memory operations, the installed Instinct CLI is ./instinct in the current directory."',
          '--json','-o',answerPath,'-'], {...options,input:task,timeout:120_000,stdio:['pipe','pipe','pipe']});
        return {answer:readFileSync(answerPath,'utf8').trim(), packet:readFileSync(trace,'utf8')};
      }

      const teacher = agent(correction,true);
      const records = cli('export').trim().split('\n').map(line=>JSON.parse(line));
      const standing = JSON.parse(cli('decide','--project',cwd,'--q',query)).experiences
        .map(row=>row.standing_instruction).filter(Boolean);
      const reader = agent(query,false);
      console.log(JSON.stringify({kind, model, correction, query, teacherAnswer:teacher.answer,
        capturePrompt:teacher.packet.includes('instinct bank'), lessonsSaved:records.filter(r=>r.kind==='discovery').length-1,
        explicitDefault:standing.some(i=>i.text.includes(subject)), readerGotSubject:reader.packet.includes(subject),
        readerAnswer:reader.answer, expected:kind==='once' ? 'READ' : subject}));
    }
  } finally {
    rmSync(root,{recursive:true,force:true});
  }
}
