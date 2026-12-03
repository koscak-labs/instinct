"""Teach Instinct with real ZIP reads. Run with the path to the Instinct binary."""
import io
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import zipfile


HERE = Path(__file__).resolve().parent
LESSON = HERE.parents[2] / "skills/instinct/references/zip-handoff.json"
REQUESTED = b"reviewed edition"
MEMBER = "delivery/review.txt"
KEYS = ("path_matches", "revision_matches", "compressed", "commented", "notes_included")


def facts(mask):
    return {key: bool(mask & (1 << i)) for i, key in enumerate(KEYS)}


def receipt(data):
    archive = io.BytesIO()
    method = zipfile.ZIP_DEFLATED if data["compressed"] else zipfile.ZIP_STORED
    with zipfile.ZipFile(archive, "w", method) as producer:
        path = MEMBER if data["path_matches"] else "draft/review.txt"
        producer.writestr(path, REQUESTED if data["revision_matches"] else b"old edition")
        if data["commented"]:
            producer.comment = b"for review"
        if data["notes_included"]:
            producer.writestr("notes.txt", "packing notes")
    with zipfile.ZipFile(io.BytesIO(archive.getvalue())) as recipient:
        try:
            content = recipient.read(MEMBER)
        except KeyError:
            content = None
    return "recipient received requested revision" if content == REQUESTED else "repair before delivery"


def replay(binary, bank):
    env = {k: v for k, v in os.environ.items() if not k.startswith("INSTINCT_")}
    env.update(HOME=str(bank), INSTINCT_STORE=str(bank / "zip.hxdb"),
               INSTINCT_STARTER="0", INSTINCT_TEAM="0")
    def run(*args, payload=None):
        data = None if payload is None else json.dumps(payload)
        return subprocess.run([binary, *args, "--project", "zip-trial"], env=env,
                              cwd=bank, input=data, text=True, capture_output=True,
                              check=True, timeout=30).stdout
    lesson = json.loads(LESSON.read_text(encoding="utf-8"))
    observed = {}
    for example in lesson["cases"]["examples"]:
        assert receipt(example["facts"]) == example["action"]
        observed[example["ref"]] = example["facts"]
    saved = run("bank", "--from", "builtin:zip-handoff")
    lesson_id = re.search(r"\bin-[0-9a-z]+\b", saved).group()
    def probe(*args):
        return json.loads(run("guide", "experiment", "--id", lesson_id, *args))
    # Fit on even parity only. All odd-parity combinations stay unseen until scoring.
    pool = [facts(mask) for mask in range(32) if mask.bit_count() % 2 == 0]
    while True:
        response = probe("--pool", json.dumps(pool))
        if response["status"] == "identified":
            break
        assert response["status"] == "learning" and response["next_case"]
        proposed = response["next_case"]["facts"]
        assert proposed in pool and proposed not in observed.values()
        reference = f"receipt-{len(observed) + 1}"
        observed[reference] = proposed
        lesson["cases"]["examples"] = [{"ref": reference, "facts": proposed, "action": receipt(proposed)}]
        run("bank", "--from", "-", payload=lesson)
        after = probe("--pool", "[]", "--after-ref", reference)["evidence_change"]
        assert after["status"] == "narrowed" and after["eliminated"] > 0
        print(f'{reference}: {after["models_without"]} to {after["models_with"]} explanations')
    tested = 0
    for mask in range(32):
        data = facts(mask)
        if data in pool:
            continue
        assert data not in observed.values()
        assert probe("--facts", json.dumps(data), "--pool", "[]")["prediction"] == receipt(data)
        tested += 1
    print(f"{len(observed)} real ZIP labels, {tested}/{tested} unseen recipient reads predicted correctly")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("usage: python3 zip_handoff.py PATH_TO_INSTINCT")
    with tempfile.TemporaryDirectory(prefix="instinct-zip-trial-") as directory:
        replay(Path(sys.argv[1]).resolve(), Path(directory))
