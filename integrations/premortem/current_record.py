"""Emit one caller-authorized current record for an Instinct correction, or no output."""
import argparse
import json
import subprocess
import sys


def select_source(packet, bindings):
    """Select a caller-owned key before spending resources collecting a record."""
    if not packet:
        return None
    lesson_id = packet.get("id")
    source = bindings.get(lesson_id) if isinstance(lesson_id, str) else None
    if not isinstance(source, str) or not source.strip() or len(source.encode()) > 120:
        return None
    return source


def select_record(packet, bindings, records):
    """Bindings and fresh records belong to the caller. A bank entry never supplies a file path."""
    source = select_source(packet, bindings)
    if source is None:
        return None
    value = records.get(source)
    if not isinstance(value, str) or not value.strip() or len(value.encode()) > 240:
        return None
    return {"source": source, "text": value}


def select_mismatch(packet, bindings, records):
    """Emit a complete, unequal pair measured by the host under the same conditions."""
    source = select_source(packet, bindings)
    record = records.get(source) if source is not None else None
    if not isinstance(record, dict):
        return None
    expected, observed = record.get("expected"), record.get("observed")
    if not isinstance(expected, str) or not isinstance(observed, str) or expected == observed:
        return None
    result = {"source": source, "expected": expected, "observed": observed}
    size = len(json.dumps(result, ensure_ascii=False).encode())
    return result if size <= 480 else None


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", default="instinct")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--mismatch", action="store_true", help="Return a bounded expected/observed pair only when it differs.")
    mode.add_argument("--select-source", action="store_true", help="Return only the authorized source key; no records required.")
    for flag in ("project", "persona", "harness", "harness-version", "machine"):
        parser.add_argument("--" + flag)
    args = parser.parse_args()
    try:
        raw = sys.stdin.buffer.read(65537)
        if len(raw) > 65536:
            raise ValueError("input exceeds 64 KiB")
        data = json.loads(raw)
        if not isinstance(data, dict) or not isinstance(data.get("correction"), str):
            raise ValueError("expected a correction string")
        for field in (("bindings",) if args.select_source else ("bindings", "records")):
            if not isinstance(data.get(field), dict):
                raise ValueError(f"expected a {field} object")
        # stdin keeps the user's correction out of the process argument list.
        if "previous_task" in data:
            if not isinstance(data["previous_task"], str):
                raise ValueError("expected a previous_task string")
            payload = json.dumps({key: data[key] for key in ("previous_task", "correction")})
            cmd = [args.binary, "premortem", "--turn", "-"]
        else:
            payload = data["correction"]
            cmd = [args.binary, "premortem", "--q", "-"]
        for flag, value in vars(args).items():
            if flag not in ("binary", "select_source", "mismatch") and value is not None:
                cmd.extend(["--" + flag.replace("_", "-"), value])
        proc = subprocess.run(cmd, input=payload, text=True, capture_output=True, check=True)
        packet = json.loads(proc.stdout) if proc.stdout.strip() else {}
        if not isinstance(packet, dict):
            raise ValueError("invalid premortem output")
        if args.select_source:
            source = select_source(packet, data["bindings"])
            result = {"source": source} if source is not None else None
        elif args.mismatch:
            result = select_mismatch(packet, data["bindings"], data["records"])
        else:
            result = select_record(packet, data["bindings"], data["records"])
        if result is not None:
            print(json.dumps(result, ensure_ascii=False))
    except (OSError, ValueError, RecursionError, subprocess.SubprocessError) as err:
        parser.exit(2, f"premortem: {err}\n")


if __name__ == "__main__":
    main()
