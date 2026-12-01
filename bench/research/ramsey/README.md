# Which Ramsey search branch can Instinct prune?

Suppose a search must color 37 vertices without producing a red four-clique or a blue copy of the seven-clique with one edge removed. A blue seven-clique also contains that forbidden blue graph. If the branch fixes all internal edge colors on 34, 35 or 36 original vertices of Geoffrey Exoo's particular coloring, every completion violates at least one of the two requirements. Instinct can prune **the entire declared branch** in that case. The general 37-vertex search remains open to this checker. [Exoo's block construction, Table III](https://cs.indstate.edu/ge/RAMSEY/oneedge.pdf) · [Pinned computational proof and independent checkers](https://github.com/koscak-labs/instinct/tree/58aa12e5a8d2007f70b516e3ae89b6e6f3bf31ba/bench/ramsey-proof)

## Try the boundary

From the repository root, run the three examples through the CLI.

```sh
cargo run --quiet --locked --offline -- research check --kind ramsey-core --input bench/research/ramsey/core34.json
cargo run --quiet --locked --offline -- research check --kind ramsey-core --input bench/research/ramsey/core33.json
cargo run --quiet --locked --offline -- research check --kind ramsey-core --input bench/research/ramsey/changed-edge.json
```

| Input | Expected decision | Why |
|---|---|---|
| [34 fixed vertices](core34.json) | `prune` | All internal colors match the published witness after deleting original vertices 0 and 25. |
| [33 fixed vertices](core33.json) | `explore` | Also deleting vertex 35 puts the branch below the proved threshold. |
| [One changed edge](changed-edge.json) | `explore` | Recoloring (1, 4) blue breaks the correspondence on the supplied 34 vertices, even though the witness identifier still matches. |

An `explore` decision leaves feasibility undetermined. This checker tests the mapping given by the caller. A different vertex mapping or a smaller matching subset may require a separate call. In particular it does not search for graph isomorphisms.

## Describe the actual branch

All seven fields below are required. The search solver must export its fixed vertex IDs and edge colors. A label, a count, or a request that says a proof has already been verified cannot supply that information.

| Field | Meaning |
|---|---|
| `target_n` | Positive integer order of the requested coloring. This proof check recognizes 37. |
| `red_forbidden`, `blue_forbidden` | The recognized strings are `K4` (red) and `K7-e` (blue). Colors are fixed. |
| `witness_sha256` | Lowercase SHA-256 of the exact [canonical witness file](witness.json). |
| `core_mode` | `complete-induced` declares that every pair among the listed vertices has a fixed color. Use e.g. `red-only` or `mutable` when constraints are partial. These modes leave the branch open. |
| `core_vertices` | The distinct original Exoo IDs (0 through 35) of the supplied vertices. Array order is immaterial. |
| `core_red_edges` | Every fixed red edge on those vertices, given as pairs of original IDs. In complete-induced mode every omitted internal pair is fixed blue. Endpoints must differ and belong to the supplied core. Repeating an undirected pair is an error. |

The checker reconstructs each expected red/blue bit from Exoo's four circulant blocks and compares it with the supplied core. The hash identifies the source. It cannot certify an arbitrary edge array. Extra fields, duplicate keys and malformed numbers or graphs fail validation. Setting `complete-induced` on a partial edge list describes a different branch by fixing every remaining pair blue. The search solver is responsible for exporting its actual constraints.

## Reproduce the pinned proof

The search-time check matches the proposed branch against a previously proved scope. To reproduce the underlying enumeration independently, download the pinned Git object and verify its files against the [SHA-256 manifest](proof.sha256). The first two commands below create a temporary checkout. The Python and C++17 checks run offline once the checkout exists. Start in the current repository root.

```sh
proof_dir=$(mktemp -d)
git init -q "$proof_dir"
git -C "$proof_dir" fetch --quiet --depth=1 https://github.com/koscak-labs/instinct.git 58aa12e5a8d2007f70b516e3ae89b6e6f3bf31ba
git -C "$proof_dir" checkout --quiet --detach FETCH_HEAD
manifest="$PWD/bench/research/ramsey/proof.sha256"
(cd "$proof_dir" && sha256sum --check "$manifest" && python3 bench/ramsey-proof/reproduce.py)
```

The Python and C++ searches agreed on all 38 classes of one- and two-vertex deletions. The 36 two-deletion classes cover all 630 choices of a fixed 34-vertex core. They leave 1,792 full candidates after testing individual new-vertex neighborhoods. All 1,792 fail. Each 35- or 36-vertex fixed core contains such a 34-vertex core. The result gives no exclusion for 33 fixed vertices. [Pinned proof explanation and source](https://github.com/koscak-labs/instinct/blob/58aa12e5a8d2007f70b516e3ae89b6e6f3bf31ba/bench/ramsey-proof/README.md)
