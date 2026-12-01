"""Generate one blinded batch from the published cases and native decisions."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import random
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
SEED = 992047


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture", type=Path)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--out", type=Path, default=HERE)
    args = parser.parse_args()
    args.out.mkdir(exist_ok=True, parents=True)
    binary = args.binary.resolve()
    data = args.fixture.read_bytes()
    rng = random.Random(SEED)
    used = set()

    def opaque(prefix):
        while True:
            token = prefix + format(rng.getrandbits(24), '06x')
            if token not in used:
                used.add(token)
                return token

    batch, key = [], {}
    for domain in json.loads(data)["domains"]:
        with tempfile.TemporaryDirectory() as work:
            env = {k:v for k,v in os.environ.items() if not k.startswith('INSTINCT_')}
            env.update(INSTINCT_PROJECT='holdout', INSTINCT_STORE=str(Path(work)/'bank.hxdb'))
            def native(*fields):
                return subprocess.check_output([binary,*fields], cwd=work, env=env, text=True, timeout=15)
            native_ids = {}
            for name, record in domain['methods'].items():
                saved = native('bank', *['--'+k+'='+v for k,v in record.items()])
                native_ids[saved.split()[1]] = name
            for case in domain['cases']:
                case_token = opaque('Q')
                method_tokens = {name:opaque('M') for name in domain['methods']}
                proposed = json.loads(native('decide','--q',case['query']))['experiences']
                options = [{'id':method_tokens[native_ids[r['id']]],'when':r['when'],'method':r['method']} for r in proposed]
                rng.shuffle(options)
                batch.append({'id':case_token,'request':case['query'],'proposed':options})
                key[case_token] = {'case':case['id'],'methods':method_tokens}
    rng.shuffle(batch)
    def save(name, value):
        (args.out/name).write_text(json.dumps(value,ensure_ascii=False,indent=2)+'\n')
    save('batch.json',batch)
    save('decoder.json',key)
    save('source.json',{'fixture_sha256':sha256(data).hexdigest(),'binary_sha256':sha256(binary.read_bytes()).hexdigest(),'seed':SEED,'cases':len(batch)})


if __name__ == '__main__':
    main()
