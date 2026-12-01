"""Log only method-selection evidence while forwarding stdio MCP to a real Instinct executable."""
import json
from pathlib import Path
import re
import subprocess
import sys
import threading

native, bank, trace = sys.argv[1:]
service = subprocess.Popen([native, 'mcp', '--store', bank], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
pending = {}
lock = threading.Lock()

def append(event):
    with lock, Path(trace).open('a') as f:
        f.write(json.dumps(event, ensure_ascii=False)+'\n')

def requests():
    for line in sys.stdin.buffer:
        doc = json.loads(line); method = doc.get('method')
        if 'id' in doc:
            params = doc.get('params', {})
            name = params.get('name') if method == 'tools/call' else method
            pending[doc['id']] = name
            if method == 'tools/call':
                args = params.get('arguments', {})
                allowed = {k:args[k] for k in ('q','k','id','paid_off','note') if k in args}
                append({'event':'host_called','tool':name,'arguments':allowed})
        service.stdin.write(line); service.stdin.flush()
    service.stdin.close()

threading.Thread(target=requests, daemon=True).start()
for line in service.stdout:
    doc=json.loads(line)
    name=pending.pop(doc.get('id'),None)
    result=doc.get('result',{})
    if name=='initialize':
        append({'event':'server_initialized','instructions':result.get('instructions','')})
    elif name=='tools/list':
        append({'event':'tools_listed','tools':[x['name'] for x in result.get('tools',[])]})
    elif name=='instinct_recall':
        reply='\n'.join(x['text'] for x in result.get('content',[]) if x.get('type')=='text')
        proposed=[]
        for block in re.split(r'\n\n(?=\[)',reply):
            how=re.search(r'^  HOW: (.+)$',block,re.M)
            when=re.search(r'^  WHEN: (.+)$',block,re.M)
            if how and when: proposed.append({'when':when[1],'method':how[1]})
        append({'event':'recall_returned','methods':proposed,'error':result.get('isError',False)})
    elif isinstance(name,str) and name.startswith('instinct_'):
        append({'event':'tool_returned','tool':name,'error':result.get('isError',False)})
    sys.stdout.buffer.write(line);sys.stdout.buffer.flush()
