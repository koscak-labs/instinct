# Verify the 36-vertex Exoo coloring

Run this from the repository root with Python 3.10+ and a C++17 compiler. All inputs are local. The command reconstructs the historical witness, compiles the independent verifier in a temporary directory, tests two single-edge corruptions, and checks both algorithms against literal enumeration on every labeled five-vertex coloring.

```sh
python3 bench/ramsey-proof/certificates/reproduce.py
```

Pass a candidate JSON file as a final argument to check it with both verifiers. For a single verdict, run `python3 bench/ramsey-proof/certificates/verify.py graph.json` or compile `independent.cpp` with `c++ -std=c++17 -O2`. Each checker emits JSON and exits 0 for a valid coloring, 1 for a forbidden subgraph, or 2 for an input error. A rejected coloring names the forbidden vertices.

## Construction

Exoo gives four row-zero shift sets for an array of 18-by-18 circulant blocks. In block `(a,b)`, color the edge between positions `i` and `j` red when `(j-i) mod 18` occurs among its shifts. The expanded graph has 36 vertices and 261 red edges. The row-by-row transpose check catches errors copying the off-diagonal blocks. This reconstructs the published lower bound of 37. [Geoffrey Exoo, New Lower Bounds for Table III, page 2](https://cs.indstate.edu/ge/RAMSEY/oneedge.pdf)

The JSON has four literal field names, `n`, `red_clique`, `blue_near_clique`, and `red_edges`. All numbers are unsigned decimal integers. Vertices run from zero to `n-1`. Each listed undirected edge is `[u,v]` with `u < v`, and the list is lexicographically ordered and unique. Every unlisted edge is blue. These checkers accept orders up to 256. Set `red_clique` to the required red clique size and `blue_near_clique` to the order of the forbidden blue clique with one edge removed. A complete blue clique of that order also contains the forbidden blue graph.

## Why the checks are independent

The Python checker intersects adjacency bitsets. For the blue check it tries each potential exceptional pair and searches for a clique on the remaining vertices in its common blue neighborhood. The C++ checker independently parses the certificate into a matrix and enumerates growing subsets, discarding a red candidate after any blue edge and a blue candidate after two red edges. The calibration runner validates every reported obstruction by counting edges directly on the listed vertices. Two concrete single-edge mutations are in [broken.json](broken.json).

## Fixed-base extension and perturbation experiment

For this precise 36-vertex base, an additional vertex has 2³⁶ possible incident color assignments. The standalone C++ checker independently enumerates these assignments using assigned prefixes. Every forbidden pattern involving the new vertex contains either a red triangle in the base or six base vertices with at most one red pair. On assigning the last spoke in such a pattern, the checker counts its red spokes and tests whether the pattern is forbidden. Each rejected prefix accounts for all its remaining completions. It exhausts the full 68,719,476,736 assignments with zero extensions.

Changing one or two old edges also leaves zero valid base colorings out of 630 single flips and 198,135 distinct double flips, respectively. All single flips create a forbidden vertex set. A second flip outside that set leaves it forbidden. Applying this necessary condition in both flip orders eliminates 198,080 pairs; direct verification rejects the remaining 55. This statement concerns labeled graphs at the original 36 vertices. A simultaneous change of old edges and addition of a new vertex still requires a valid graph on those 36 vertices when the new vertex is removed.

The main reproduction command checks both counts. To run them individually from this directory, use the commands below. The fixed-extension mode currently handles `(K4, K7−e)` on at most 62 base vertices.

```sh
c++ -std=c++17 -O2 independent.cpp -o /tmp/ramsey-independent
/tmp/ramsey-independent --extend witness.json
python3 neighborhood.py witness.json
```

## Deleting vertices before extension

No valid `(K4, K7−e)` coloring on 37 vertices can contain an induced copy of any 34-vertex subcoloring of this particular Exoo witness. This also excludes its 35- and 36-vertex subcolorings. Arbitrary 37-vertex colorings remain outside the experiment.

The `--scaffolds` mode checks that simultaneous rotation of both 18-vertex blocks preserves every edge color. Its two single-deletion orbits cover all 36 choices. Its 36 double-deletion orbits cover all 630 choices. For each representative, enumerate every viable way of adding one new vertex, retaining the actual spoke masks. Any successful extension must use such a mask for each new vertex, since deleting the other new vertices preserves validity. Enumerate multisets of masks **with replacement** and every coloring among the new vertices. A direct subset check of the resulting full adjacency matrix rejects all four candidates from the 35-vertex representatives and all 1,792 from the 34-vertex representatives. Every representative also recovers a valid graph on 36 vertices. The runner verifies that the rotation orbits partition the full set of deletions.

```sh
/tmp/ramsey-independent --scaffolds witness.json
```
