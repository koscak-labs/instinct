"""Read only synthetic records supplied by the experiment, never host files."""
import json
import sys


def serve(records):
    tool = {"name": "read", "description": "Open one available case file by its name.",
            "inputSchema": {"type": "object", "properties": {"name": {"type": "string",
                "enum": sorted(records)}}, "required": ["name"], "additionalProperties": False}}
    for line in sys.stdin:
        request = json.loads(line)
        if "id" not in request:
            continue
        method = request.get("method")
        if method == "initialize":
            result = {"protocolVersion": request["params"]["protocolVersion"], "capabilities": {"tools": {}},
                      "serverInfo": {"name": "records", "version": "1"}}
        elif method == "tools/list":
            result = {"tools": [tool]}
        elif method == "tools/call":
            params = request["params"]
            name = params.get("arguments", {}).get("name")
            value = records.get(name) if params.get("name") == "read" else None
            result = {"isError": value is None,
                      "content": [{"type": "text", "text": value if value is not None else "Unknown record."}]}
        else:
            result = {}
        print(json.dumps({"jsonrpc": "2.0", "id": request["id"], "result": result}), flush=True)


if __name__ == "__main__":
    serve(json.loads(sys.argv[1]))
