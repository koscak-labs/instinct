"""Reproduce the installed CLI, resident MCP, bank, and recorded agent handoff offline."""
from contextlib import contextmanager
import hashlib
import itertools
import json
import os
import runpy
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ENV = {key: value for key, value in os.environ.items() if not key.startswith("INSTINCT_")}

def expect(condition, error):
    if not condition:
        raise ValueError(error)

def read(path):
    return json.loads(path.read_text())

def cli(binary, *args, data=None, ok=True):
    result = subprocess.run([binary, *args], input=data, text=True, capture_output=True, env=ENV)
    expect((result.returncode == 0) == ok, (args, result.stderr))
    return result.stdout.strip()

@contextmanager
def mcp(binary, bank):
    with subprocess.Popen([binary, "mcp", "--store", bank], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          text=True, env=ENV) as proc:
        def request(name, args, is_error=False):
            arguments = args if isinstance(args, str) else json.dumps(args)
            message = '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":' + json.dumps(name) + ',"arguments":' + arguments + '}}'
            proc.stdin.write(message + "\n")
            proc.stdin.flush()
            packet = json.loads(proc.stdout.readline())
            if "error" in packet:
                expect(is_error and packet["error"]["code"] == -32700, packet)
                return packet["error"]["message"]
            result = packet["result"]
            expect(result["isError"] == is_error, (name, result))
            return result["content"][0]["text"]
        try:
            yield request
        finally:
            proc.stdin.close()

def ramsey(binary, request):
    path = HERE / "ramsey"
    template = read(path / "core34.json")
    witness = read(path / "witness.json")
    expect(hashlib.sha256((path / "witness.json").read_bytes()).hexdigest() == template["witness_sha256"], "witness changed")
    for excluded in itertools.combinations(range(witness["n"]), 2):
        payload = dict(template, core_vertices=[i for i in range(witness["n"]) if i not in excluded],
                       core_red_edges=[edge for edge in witness["red_edges"] if all(i not in excluded for i in edge)])
        receipt = json.loads(request("instinct_research_check", {"kind": "ramsey-core", "input": payload}))
        expect(receipt["decision"] == "prune", excluded)
    for name, decision in (("core34", "prune"), ("core33", "explore"), ("changed-edge", "explore")):
        file = path / (name + ".json")
        payload = read(file)
        actual = cli(binary, "research", "check", "--kind", "ramsey-core", "--input", str(file))
        remote = request("instinct_research_check", {"kind":"ramsey-core", "input":payload})
        expect(actual == remote and json.loads(actual)["decision"] == decision, name)
    text = json.dumps(template)
    for malformed in (text.replace('"target_n": 37', '"target_n": 37.000000000000000000001'),
                      text.replace('"target_n": 37', '"target_n": 37, "target_n": 36'),
                      text.replace('"target_n"', r'"\u+074arget_n"')):
        expect(malformed != text, "malformed control not exercised")
        cli(binary, "research", "check", "--kind", "ramsey-core", "--input", "-", data=malformed, ok=False)
        request("instinct_research_check", '{"kind":"ramsey-core","input":' + malformed + '}', is_error=True)
    print("All 630 labeled Ramsey cores matched the pinned witness over MCP. CLI and MCP agree at the boundary.")

def utility(binary, bank):
    args = ["--kind", "room-swap", "--store", str(bank), "--project", "public-timetable"]
    def status():
        return json.loads(cli(binary, "research", "status", *args))
    expect(not status()["banked"], "unexpected seed")
    for _ in range(2):
        cli(binary, "research", "learn", *args)
    first = status()
    expect(first["banked"] and (first["hits"], first["misses"]) == (0,0), first)
    decision = json.loads(cli(binary, "decide", "--store", str(bank), "--project", "public-timetable",
                              "--q", "Can two rooms be interchanged in this timetable?"))
    expect(any(x.get("id") == first["lesson_id"] for x in decision["experiences"]), decision)
    for mark, key, ok in (("hit","case-a",True), ("hit","case-a",True), ("miss","case-a",False), ("miss","case-b",True)):
        cli(binary, mark, first["lesson_id"], "--store", str(bank), "--outcome-id", key, ok=ok)
    last = status()
    expect((last["hits"], last["misses"]) == (1,1), last)
    conflict = bank.with_name("conflict.hxdb")
    lesson = json.loads(cli(binary, "export", "--store", str(bank)).splitlines()[0])
    fields = {k:lesson[k] for k in ("title", "when", "found", "how", "evidence", "reconsider", "tags")}
    fields["how"] = "Discard every assignment."
    cli(binary, "bank", "--store", str(conflict), "--project", "public-timetable",
        *(part for k,v in fields.items() for part in ("--"+k, v)))
    snapshot = cli(binary, "export", "--store", str(conflict))
    for op in ("status", "learn"):
        cli(binary, "research", op, "--kind", "room-swap", "--store", str(conflict), "--project", "public-timetable", ok=False)
    expect(cli(binary, "export", "--store", str(conflict)) == snapshot, "conflicting local lesson altered")
    print("Helix DB persisted the method, retrieved it in another process and counted each keyed outcome once.")

def handoff(binary, bank):
    path = HERE / "handoff"
    for row in (path / "protocol.sha256").read_text().splitlines():
        digest, filename = row.split(maxsplit=1)
        expect(hashlib.sha256((path / filename).read_bytes()).hexdigest() == digest, filename)
    teacher = read(path / "recorded/teacher.json")["answer"]
    fields = [item for k, v in teacher.items() for item in ("--"+k, v)]
    cli(binary, "bank", "--store", str(bank), *fields)
    models = read(path / "cases.json")
    expected = read(path / "expected.json")
    enumerate_schedules = runpy.run_path(str(HERE / "rooms/verify.py"))["enumerate_schedules"]
    for case, model in models.items():
        schedules = enumerate_schedules(model)
        a, b = [next(i for i, room in enumerate(model["rooms"]) if room["id"] == name) for name in model["swap"]]
        flip = {a:b, b:a}
        symmetric = all(schedules.get(tuple((slot, flip.get(room,room)) for slot,room in solution)) == cost
                        for solution, cost in schedules.items())
        oracle = ["keep_representative" if symmetric else "explore", min(schedules.values())]
        expect(oracle == expected[case], (case,oracle))
    seen = set()
    with mcp(binary, bank) as request:
        logged = read(path / "recorded/instinct.json")["calls"]
        for call in logged:
            name = call["tool"].removeprefix("mcp__instinct__")
            reply = request(name, call["input"])
            if name == "instinct_recall":
                expect(teacher["how"] in reply, "teacher method missing from recorded recall query")
                seen.add("recall")
            elif name == "instinct_research_check":
                case, = (label for label, model in models.items() if call["input"]["input"] == model)
                expect(json.loads(reply)["decision"] == expected[case][0], case)
                seen.add(case)
            else:
                raise ValueError(name)
    expect(seen == {"recall", *models}, seen)
    for arm in ("unaided", "pasted", "instinct"):
        rows = read(path / f"recorded/{arm}.json")["answer"]["results"]
        expect([r["case"] for r in rows] == list(expected), arm)
        expect(all([r["decision"],r["minimum"]] == expected[r["case"]] for r in rows), arm)
    print("Recorded fresh-agent calls replayed with the teacher's actual words and the three original models; all arms scored 3/3.")

def main():
    binary = str(Path(sys.argv[1]).resolve(strict=True))
    with tempfile.TemporaryDirectory() as work:
        bank = Path(work)/"example.hxdb"
        with mcp(binary, bank) as request:
            for kind, verdict in (("ramsey-core","prune"),("room-swap","keep_representative")):
                sample = cli(binary, "research", "example", "--kind", kind)
                expect(json.loads(sample) == json.loads(request("instinct_research_example", {"kind":kind})), kind)
                result = cli(binary, "research", "check", "--kind", kind, "--input", "-", data=sample)
                expect(json.loads(result)["decision"] == verdict, kind)
            ramsey(binary, request)
        expect(not bank.exists(), "proof check created a bank")
        utility(binary, bank)
        handoff(binary, Path(work)/"handoff.hxdb")
if __name__ == "__main__":
    main()
