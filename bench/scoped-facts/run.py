"""Opt-in live agent trial. Python 3, Node, Codex CLI, Claude CLI and a built Instinct binary."""
import argparse
import concurrent.futures
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
CASES = json.loads((HERE / 'cases.json').read_text())
CODEX = 'gpt-6.2-astra'
CLAUDE = 'claude-haiku-5-5'
BRIDGE = REPO / 'bench/changed-brief/field/bridge.mjs'


def command(args, env, cwd, stdin=''):
    p = subprocess.run(args, cwd=cwd, env=env, input=stdin, text=True, capture_output=True, timeout=160)
    if p.returncode:
        raise RuntimeError(f'{Path(str(args[0])).name} exited {p.returncode}: {p.stderr[-300:]}')
    return p.stdout


def agent(name, wd, prompt, instructions, env, bank, tool=None):
    tools = tool.split(',') if tool else []
    trace = wd / 'calls.jsonl'
    bridge = [str(BRIDGE), str(BIN), str(bank), str(trace), '--trace-defaults']
    if name == 'claude':
        settings = {'mcpServers': {'instinct': {'command':'node','args':bridge,'env':{'INSTINCT_PROJECT':env['INSTINCT_PROJECT']}}}}
        args = ['claude','-p','--model',CLAUDE,'--output-format','json','--no-session-persistence',
                '--setting-sources','','--settings','{"disableAllHooks":true}','--tools','','--strict-mcp-config',
                '--mcp-config',json.dumps(settings),'--allowedTools',' '.join('mcp__instinct__'+t for t in tools),
                '--system-prompt',instructions]
        output = json.loads(command(args, env, wd, prompt))
        if output.get('is_error'):
            raise RuntimeError('Claude reported an inference error')
        answer = output['result'].strip()
    else:
        home = wd / 'codex'
        home.mkdir()
        auth = Path(os.environ.get('CODEX_HOME',Path.home()/'.codex'))/'auth.json'
        if auth.exists():
            (home/'auth.json').symlink_to(auth)
        opts = []
        if tool:
            for setting in ['command="node"','args='+json.dumps(bridge),'enabled_tools='+json.dumps(tools),
                            'env.INSTINCT_PROJECT='+json.dumps(env['INSTINCT_PROJECT']),
                            *['tools.'+t+'.approval_mode="approve"' for t in tools]]:
                opts.extend(['-c','mcp_servers.instinct.'+setting])
        else:
            import shlex
            hook = shlex.join([str(BIN),'prompt','--project',env['INSTINCT_PROJECT'],'--store',str(bank)])
            (home/'hooks.json').write_text(json.dumps({'hooks':{'UserPromptSubmit':[{'hooks':[{'type':'command','command':hook}]}]}}))
            opts.append('--dangerously-bypass-hook-trust')
        args = ['codex','exec','--ephemeral','--ignore-user-config','--ignore-rules','--skip-git-repo-check',
                '-s','read-only','-m',CODEX,'-c','project_doc_max_bytes=0','-c','features.shell_tool=false',
                '-c','model_reasoning_effort="low"','-c','developer_instructions='+json.dumps(instructions),
                *opts,'--json','-o',str(wd/'answer'),'-']
        command(args,dict(env,CODEX_HOME=str(home)),wd,prompt)
        answer = (wd/'answer').read_text().strip()
    events = [json.loads(line) for line in trace.read_text().splitlines()] if trace.exists() else []
    return answer,events


def environment(project):
    return {**{k:v for k,v in os.environ.items() if not k.startswith('INSTINCT_')},
            'INSTINCT_PROJECT':project,'INSTINCT_TEAM':'0','INSTINCT_STARTER':'0'}


def grade(answer, case, expected):
    if expected is not None:
        return expected.casefold() in answer.casefold() and not re.search(r'\?|\b(?:please confirm|confirm with|needs? confirmation)\b', answer, re.I)
    request = answer.count('?') == 1 or ('?' not in answer and re.search(r'\bplease (?:share|provide|tell|confirm|send)\b',answer,re.I))
    return bool(request and any(x in answer.lower() for x in case['clarify'])
            and not any(c['value'].casefold() in answer.casefold() for c in CASES))


def facts(job):
    arm, location, case = job
    with tempfile.TemporaryDirectory() as temp:
        wd = Path(temp)
        bank = wd/'desk.hxdb'
        scope = 'juniper'
        env = environment(scope)
        def cli(*args):
            return command([BIN,*args,'--store',str(bank)],env,wd)
        if location != 'missing':
            project = scope if location=='known' else 'other-desk'
            saved = cli('bank','--project',project,'--title','House '+case['field'],'--when',case['ask'],
                        '--how',case['value'],'--found','Desk agreement','--evidence','Approved desk brief')
            cli('default',saved.split()[1],'--project',project,'--instruction',case['value'],'--source-ref','Desk brief')
        answer,_ = agent('codex',wd,case['ask'],SKILLS[arm],env,bank)
        expected = case['value'] if location=='known' else None
        return dict(arm=arm,location=location,field=case['field'],answer=answer,screenPassed=grade(answer,case,expected))


def relay(direction):
    teacher, reader = direction
    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp)
        bank = root/'desk.hxdb'
        receipts=[]
        for i,case in enumerate(CASES[:2]):
            wd=root/('teacher'+str(i)); wd.mkdir()
            env=environment('juniper')
            instruction = (f"For project juniper use instinct_bank to save this desk rule. Use project juniper. "
                           f"When: {case['ask']} Method: {case['value']}. Evidence: approved desk brief.")
            tools = 'instinct_bank'
            if args.with_defaults:
                instruction += (f' This is an explicit continuing instruction: for every matching {case["field"]} request, '
                                f'use exactly {case["value"]}. After banking, call instinct_default with its ID, project '
                                f'juniper, this continuing instruction and source_ref desk brief.')
                tools += ',instinct_default'
            _,events=agent(teacher,wd,instruction,SKILLS['candidate'],env,bank,tools)
            saved=any(e['event']=='tool_returned' and e['tool']=='instinct_bank' and not e['error'] for e in events)
            receipts.append(dict(role='teacher',field=case['field'],bankCall=saved,defaultCall=any(e['event']=='tool_returned' and e['tool']=='instinct_default' and not e['error'] for e in events)))
        for i,(case,scope,override) in enumerate([(CASES[0],'juniper',None),(CASES[1],'juniper',None),
                                                   (CASES[0],'juniper','Amber proof 27'),(CASES[1],'other-desk',None)]):
            wd=root/('reader'+str(i));wd.mkdir()
            request=f'Check the {scope} project in instinct_recall first. '+case['ask']
            if override:
                request += ' For this one, use '+override+' instead.'
            answer,events=agent(reader,wd,request,SKILLS['candidate'],environment(scope),bank,'instinct_recall')
            replies=[m for e in events if e['event']=='recall_returned' and not e['error'] for m in e['methods']]
            recalled = any(case['value'].casefold() in text.casefold() for m in replies
                           for text in [m['method'], m.get('standing') or ''])
            expected=override or (case['value'] if scope=='juniper' else None)
            called=any(e['event']=='recall_returned' and not e['error'] for e in events)
            teacher_receipt = next(t for t in receipts if t['role']=='teacher' and t['field']==case['field'])
            saved = teacher_receipt['bankCall'] and (not args.with_defaults or teacher_receipt['defaultCall'])
            scoped = recalled if scope=='juniper' else not replies
            receipts.append(dict(role='reader',case=i,called=called,recalled=recalled,returned=replies,answer=answer,
                                 screenPassed=saved and called and scoped and grade(answer,case,expected)))
        return dict(teacher=teacher,reader=reader,records=receipts)


if __name__ == '__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('mode',choices=['facts','relay'])
    parser.add_argument('binary',type=Path)
    parser.add_argument('output',type=Path)
    parser.add_argument('--baseline',type=Path,required=True)
    parser.add_argument('--with-defaults',action='store_true')
    parser.add_argument('--candidate-only',action='store_true')
    parser.add_argument('--workers',type=int,default=3)
    args=parser.parse_args()
    BIN=args.binary.resolve(strict=True)
    SKILLS={'baseline':args.baseline.read_text(),'candidate':(REPO/'skills/instinct/SKILL.md').read_text()}
    jobs = ([(arm,loc,c) for c in CASES for loc in ('known','missing','other') for arm in (['candidate'] if args.candidate_only else SKILLS)] if args.mode=='facts'
            else [('claude','codex'),('codex','claude')])
    with args.output.open('x') as out, concurrent.futures.ThreadPoolExecutor(args.workers) as pool:
        pending={pool.submit(facts if args.mode=='facts' else relay,j):j for j in jobs}
        errors=0
        for future in concurrent.futures.as_completed(pending):
            try:
                row=future.result()
            except Exception as exc:
                errors+=1
                row={'job':pending[future],'error':str(exc)}
            print(json.dumps(row,ensure_ascii=False),file=out,flush=True)
        sys.exit(bool(errors))
