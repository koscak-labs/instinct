# Read-only content manifest verification

`instinct check content --root ABS_DIR --input MANIFEST|-` checks an explicitly granted trusted, quiescent staging directory against exact relative file names, byte lengths and SHA-256 values. It executes no command, uploads nothing and grants no action authority.

```json
{
  "schema": "instinct.content-manifest/v1",
  "files": [{"path":"file","bytes":3,"sha256":"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"}],
  "assumptions": {"trusted_quiescent_staging":true},
  "max_bytes": 67108864
}
```

The digest above is the standard SHA-256 value for `abc`. A manifest may additionally carry an exact check `scope`. There is no implicit current environment scope or root. The root must be supplied on the command line; manifest fields cannot widen access.

Before opening file contents, the adapter uses the existing inventory observer to check exact inventory (including inferred parent directories), required files, symlink rejection, and the staging assumption. Missing or extra entries fail without reading contents. Missing assumptions and incomplete/unsupported observations abstain. A complete inventory does not establish that the caller-supplied manifest is trustworthy.

For matching-size regular files, the adapter compares metadata before/open/after read and computes SHA-256 of the bytes actually read. It reobserves the whole inventory after content reads. Visible changes cause abstention; static size or digest differences fail. A PASS means the supplied manifest matches observed file bytes under the explicit assumptions, not that those bytes are secret-free, authentic, safe or suitable to publish.

## Bounds and filesystem limits

- Input ≤1 MiB; output ≤64 KiB; files plus inferred parent directories ≤10,000.
- Maximum 64 MiB expected/read file content, optionally narrowed by `max_bytes`. An extra byte may be read to detect budget overflow; that detection yields abstention.
- Relative paths have no empty, dot or dot-dot components, backslashes, colons, NUL or leading slash. Unsupported names are rejected rather than normalized.
- Content is read one file at a time; the current digest implementation buffers up to the granted byte limit. Counts describe logical content bytes, not allocator or kernel-memory usage.
- Uses the existing Unix trusted-staging inventory boundary. Portable path metadata checks followed by open do **not** prevent a hostile concurrent symlink replacement, mount swap or all TOCTOU races. Do not use this as a hostile-tree sandbox.
- Metadata equality is only a change detector. It cannot prove a simultaneous atomic snapshot of all files. The caller must actually provide a quiescent tree.
- No content bytes, raw root path or mismatch filename are printed. Scope values supplied explicitly are preserved; output is not an authenticated receipt. `authorization` is always `not_evaluated`.

Output distinguishes `adapter_observed_file_bytes` from `caller_supplied_manifest`, includes `files_hashed` and `bytes_read`, and retains the trusted-staging premise for complete observations. Unsupported platforms abstain without reading file contents.
