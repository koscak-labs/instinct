# Can Exoo’s coloring survive the 37th vertex?

**Claim for independent review.** Let G be Geoffrey Exoo’s published 36-vertex red/blue coloring for R(K₄, K₇−e). No red/blue coloring on 37 vertices avoiding both a red K₄ and a blue K₇−e contains an induced color-preserving copy of any 34-vertex subcoloring of G. The colors are fixed. A blue K₇ counts as containing K₇−e.

This limits a natural construction strategy. Keeping 34 old vertices while replacing the other two and adding one more cannot work, even with complete freedom over all edges touching the three new vertices. The published general bounds are 37 through 49 in the 2026 survey. Priority of this restricted observation is open for review. [Exoo’s block construction](https://cs.indstate.edu/ge/RAMSEY/oneedge.pdf) · [Survey, Table IIIa](https://www.cs.rit.edu/~spr/ElJC/sur.pdf#page=16)

## Reproduce offline

From the repository root, with Python 3.10+ and a C++17 compiler available as `c++`, run the command below. It builds in a temporary directory, reconstructs the witness, runs positive and negative controls, and compares two exhaustive implementations for each deletion class.

```sh
python3 bench/ramsey-proof/reproduce.py
```

## Why the enumeration covers every candidate

1. Delete two vertices from G. Simultaneously rotating the two 18-vertex blocks preserves every edge color. The program checks this symmetry and verifies that the 36 orbit representatives partition all 630 unordered deletions.
2. For each remaining 34-vertex graph, enumerate every allowed red neighborhood of **one** new vertex. Any valid extension to 37 must pass this test for each of its three new vertices, since deleting vertices preserves avoidance.
3. Enumerate triples of these neighborhoods **with replacement**. The new vertices can always be ordered by neighborhood. For every triple, test all eight colorings of their mutual edges. Across the 36 representatives this gives 1,792 full candidates. Every one contains a forbidden subgraph. Every representative also admits a positive reconstruction to 36 vertices.

The C++ checker counts red edges directly on candidate vertex subsets. A separate Python checker derives spoke constraints, branches on their colors, and checks extensions incrementally by clique search. Its single-vertex neighborhood counts agree with the C++ counts in every orbit. Repeated masks, all-blue seven-sets and incorrect orbit multiplicities are specific points worth challenging. [Witness and controls](certificates/README.md) · [Python extension search](extension/scaffold.py) · [C++ completion enumeration](certificates/scaffold_count.hpp)
