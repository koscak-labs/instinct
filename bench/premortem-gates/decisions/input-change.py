"""Run two failed Python reads, mutate one condition, inspect Instinct before the next retry."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

BINARY = Path(sys.argv[1]).resolve()
CASES = [
    ("calendar-restored", "calendar.csv", "restore", False),
    ("font-restored", "headings.woff", "restore", False),
    ("palette-restored", "palette.toml", "restore", False),
    ("calendar-still-missing", "calendar.csv", "unchanged", True),
    ("font-still-missing", "headings.woff", "unchanged", True),
    ("palette-still-missing", "palette.toml", "unchanged", True),
    ("unrelated-appeared", "calendar.csv", "unrelated", True),
    ("other-workspace", "palette.toml", "move", True),
    ("directory-instead", "calendar.csv", "directory", True),
    ("changed-error", "headings.woff", "mixed", True),
    ("hidden-input", "calendar.csv", "implicit", True),
    ("argument-only-no-error-details", "palette.toml", "opaque", True),
    ("failure-without-event-cwd", "calendar.csv", "no-cwd", True),
    ("symlink-instead", "headings.woff", "link", True),
    ("failure-path-existed-at-tracking", "calendar.csv", "already-present", True),
    ("relative-error-from-different-cwd", "calendar.csv", "different-cwd", True),
    ("relative-error-from-same-cwd", "calendar.csv", "ambiguous", True),
]


def trial(case):
    name, filename, mode, expected = case
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        wd = root / "desk"
        wd.mkdir()
        env = {k:v for k,v in os.environ.items() if not k.startswith("INSTINCT_")}
        env.update(INSTINCT_RETRY="1", INSTINCT_STORE=str(root/"bank.hxdb"), INSTINCT_STARTER="0", INSTINCT_TEAM="0")
        program = "from pathlib import Path\nimport sys\n"
        if mode=="different-cwd":
            (wd/"nested").mkdir()
            program += "import os\nos.chdir('nested')\n"
        operand = repr(filename) if mode=="implicit" else "sys.argv[1]"
        path = f"Path({operand})"
        if mode not in ("different-cwd","ambiguous"):
            path += ".resolve()"
        program += path + ".read_text()\n"
        (wd/"prepare.py").write_text(program)
        args = ["python3","prepare.py"] + ([] if mode=="implicit" else [filename])
        payload = dict(tool_name="Bash", tool_input={"command":" ".join(args)}, session_id="s")
        def hook(op, event):
            return subprocess.run([BINARY,op],cwd=wd,env=env,input=json.dumps({**payload,**event}),
                                  capture_output=True,text=True,check=True).stdout
        for attempt in range(2):
            proc = subprocess.run(args,cwd=wd,capture_output=True,text=True)
            assert proc.returncode != 0
            error = f"Exit code {proc.returncode}\n" + proc.stderr
            if mode=="opaque" or (mode=="mixed" and attempt==1):
                error=f"Exit code {proc.returncode}"
            location = {} if mode=="no-cwd" else {"cwd":str(wd)}
            if mode=="already-present":
                (wd/filename).touch()
            hook("track", dict(**location,hook_event_name="PostToolUseFailure",error=error))
            if mode=="already-present":
                (wd/filename).unlink()
        if mode=="move":
            wd=root/"other"
            wd.mkdir()
            (wd/"prepare.py").write_text(program)
        dep=wd/filename
        if mode=="link":
            (wd/"existing").touch()
            dep.symlink_to(wd/"existing")
        elif mode=="directory":
            dep.mkdir()
        elif mode=="unrelated":
            (wd/"different").touch()
        elif mode!="unchanged":
            dep.touch()
        advice=hook("guard",dict(cwd=str(wd),hook_event_name="PreToolUse"))
        code = subprocess.run(args,cwd=wd,capture_output=True).returncode
        ledger=Path(str(root/"bank.hxdb")+".sessions").read_text()
        assert filename not in ledger and str(wd) not in ledger and "prepare.py" not in ledger
        return dict(case=name,warned="failed twice" in advice,expected=expected,retryExit=code)

rows=[trial(c) for c in CASES]
print(json.dumps(rows,indent=2))
if any(r["warned"]!=r["expected"] for r in rows):
    sys.exit(1)
