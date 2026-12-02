"""Emit one caller-authorized current record for an Instinct correction, or no output."""
import argparse
import json
import subprocess
import sys


def select_record(packet, bindings, records):
    """Bindings and fresh records belong to the caller. A bank entry never supplies a file path."""
    if not packet:
        return None
    lesson_id = packet.get("id")
    source = bindings.get(lesson_id) if isinstance(lesson_id, str) else None
    if not isinstance(source, str) or not source or len(source.encode()) > 120:
        return None
    value = records.get(source)
    if not isinstance(value, str) or not value.strip() or len(value.encode()) > 240:
        return None
    return {"source": source, "text": value}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", default="instinct")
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
        for field in ("bindings", "records"):
            if not isinstance(data.get(field), dict):
                raise ValueError(f"expected a {field} object")
        # stdin keeps the user's correction out of the process argument list.
        cmd = [args.binary, "premortem", "--q", "-"]
        for flag, value in vars(args).items():
            if flag != "binary" and value is not None:
                cmd.extend(["--" + flag.replace("_", "-"), value])
        proc = subprocess.run(cmd, input=data["correction"], text=True, capture_output=True, check=True)
        packet = json.loads(proc.stdout) if proc.stdout.strip() else {}
        if not isinstance(packet, dict):
            raise ValueError("invalid premortem output")
        result = select_record(packet, data["bindings"], data["records"])
        if result is not None:
            print(json.dumps(result, ensure_ascii=False))
    except (OSError, ValueError, RecursionError, subprocess.SubprocessError) as err:
        parser.exit(2, f"premortem: {err}\n")


if __name__ == "__main__":
    main()
