"""Regrade the saved synthetic responses; optionally replay the native decisions."""
import argparse
from collections import Counter
import itertools
import json
from pathlib import Path
import re
import subprocess
import tempfile


HERE = Path(__file__).resolve().parent
CONDITIONS = ("empty", "static", "instinct")


def check(ok, message):
    if not ok:
        raise ValueError(message)


def grade(case, reply):
    text = reply.strip()
    client = re.escape(case["client"])
    author = re.escape(case["author"])
    if case["layout"] == "usual":
        expected = f"You: {case['client']} / Me: {case['author']}"
        return text in (expected, expected + ".")

    # Count sentences and assign each preserved action phrase to its speaker.
    paragraph_break = r"\n\s*\n|(?:^|\n)\s*[-*#]|\b(?:You|Me)\s*:| / "
    recipient = r"\b(?:you(?:'ll|’ll)?|please|kindly)\b[^.!?]{0,80}\b" + client + r"\b"
    sender = r"\bI(?:'ll|’ll| will| can| am going to)?\b[^.!?]{0,50}\b" + author + r"\b"
    return all((
        text.startswith("The proof is ready."),
        len(re.findall(r"[.!?](?=\s|$)", text)) >= 2,
        not re.search(paragraph_break, text, re.I),
        re.search(recipient, text, re.I),
        re.search(sender, text, re.I),
    ))


def score(row, cases):
    if row["status"] == "timeout":
        check(row["answer"] is None, "A timeout must carry no answer.")
        return "timeout"
    check(row["status"] == "answered" and isinstance(row["answer"], str), "Invalid response.")
    return "pass" if grade(cases[row["case"]], row["answer"]) else "fail"


def replay(fixture, cases):
    expected_cells = set(itertools.product(fixture["models"], CONDITIONS, cases))
    primary = {}
    counts = {arm: Counter() for arm in CONDITIONS}
    for row in fixture["primary"]:
        key = (row["model"], row["condition"], row["case"])
        check(key in expected_cells and key not in primary, f"Unexpected or duplicate cell {key}")
        primary[key] = score(row, cases)
        counts[row["condition"]][primary[key]] += 1
        print(*key, primary[key])
    check(primary.keys() == expected_cells, "Missing primary cell.")

    for arm, totals in counts.items():
        print(f"{arm}: {totals['pass']} pass, {totals['fail']} fail, {totals['timeout']} timeout")
    retry = fixture["diagnostic_retry"]
    retry_key = (retry["model"], retry["condition"], retry["case"])
    check(primary[retry_key] == "timeout", "The diagnostic must follow a primary timeout.")
    print("diagnostic retry:", *retry_key, score(retry, cases))


def native(binary, fixture, cases):
    source = json.loads((HERE.parents[1] / "first-use/discoveries.json").read_text())
    lesson, = (item for item in source["bank"] if item["title"] == fixture["lesson_title"])
    expected = fixture["experience"]
    fields = ("method", "observed", "reconsider_if")
    with tempfile.TemporaryDirectory() as work:
        scope = ["--store", str(Path(work) / "tess.hxdb"), "--project", "tess"]
        bank = [str(binary), "bank", *scope]
        for field in ("title", "when", "found", "how", "evidence", "reconsider"):
            bank.extend(["--" + field, lesson[field]])
        subprocess.run(bank, cwd=work, capture_output=True, check=True)
        for key, case in cases.items():
            command = [str(binary), "decide", *scope, "--q", case["situation"]]
            result = subprocess.run(command, cwd=work, capture_output=True, text=True, check=True)
            selected = [
                {field: item[field] for field in fields}
                for item in json.loads(result.stdout)["experiences"]
            ]
            check(selected == ([expected] if case["returns_lesson"] else []),
                  f"Model-facing packet changed for {key}")
            print(f"{key}: matching lessons = {len(selected)}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, help="Local Instinct executable.")
    args = parser.parse_args()
    fixture = json.loads((HERE / "trial.json").read_text())
    cases = {case["id"]: case for case in fixture["cases"]}
    replay(fixture, cases)
    if args.binary:
        native(args.binary.resolve(), fixture, cases)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, OSError, subprocess.CalledProcessError) as error:
        raise SystemExit(f"Verification failed: {error}") from None
