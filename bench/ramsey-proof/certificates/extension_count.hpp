// Independent spoke enumeration for extending a fixed (K4, K7-e) base.
// This code never constructs CNF, calls a SAT solver, or reads its results.
#include <array>
#include <cstdint>

namespace extension {
using Mask = std::uint64_t;
struct ClosingSets {
    std::vector<Mask> triangles;
    std::vector<Mask> six_blue;
    std::vector<Mask> six_with_one_red;
};

// Enumerate EVERY set of six base vertices. Its direct count of red edges
// bounds how many red spokes can still create a forbidden blue K7-e.
void classify_six(const Matrix& red, int next, int selected, Mask mask,
                  int internal_red, std::array<int, 6>& chosen, std::vector<ClosingSets>& sets) {
    for (int v = next; v + 6 - selected <= static_cast<int>(red.size()); ++v) {
        int count = internal_red;
        for (int i = 0; i < selected; ++i) count += red[v][chosen[i]];
        Mask extended = mask | (Mask(1) << v);
        if (selected == 5) {
            if (count == 0) sets[v].six_blue.push_back(extended);
            if (count == 1) sets[v].six_with_one_red.push_back(extended);
        } else {
            chosen[selected] = v;
            classify_six(red, v + 1, selected + 1, extended, count, chosen, sets);
        }
    }
}

bool forbidden(const ClosingSets& sets, Mask red_spokes) {
    for (auto mask : sets.triangles) {
        if ((mask & red_spokes) == mask) return true;
    }
    for (auto mask : sets.six_blue) {
        Mask x = mask & red_spokes;
        if ((x & (x - 1)) == 0) return true; // zero or one red spoke
    }
    for (auto mask : sets.six_with_one_red) {
        if ((mask & red_spokes) == 0) return true;
    }
    return false;
}

struct Counts { Mask valid = 0, rejected = 0, nodes = 0; };

void visit(const std::vector<ClosingSets>& sets, int depth, Mask red_spokes, Counts& totals, std::vector<Mask>* masks) {
    ++totals.nodes;
    const int n = static_cast<int>(sets.size());
    if (depth && forbidden(sets[depth - 1], red_spokes)) {
        // Every completion retains the forbidden vertices already assigned.
        totals.rejected += Mask(1) << (n - depth);
    } else if (depth == n) {
        ++totals.valid;
        if (masks) masks->push_back(red_spokes);
    } else {
        visit(sets, depth + 1, red_spokes, totals, masks);
        visit(sets, depth + 1, red_spokes | (Mask(1) << depth), totals, masks);
    }
}

Counts enumerate(const Matrix& red, std::vector<Mask>* masks = nullptr) {
    const int n = static_cast<int>(red.size());
    if (n > 62) throw std::invalid_argument("extension enumeration supports up to 62 vertices");
    std::vector<ClosingSets> sets(n);
    for (int c = 2; c < n; ++c) {
        for (int b = 1; b < c; ++b) {
            for (int a = 0; a < b; ++a) {
                if (red[a][b] && red[b][c] && red[a][c])
                    sets[c].triangles.push_back((Mask(1) << a) | (Mask(1) << b) | (Mask(1) << c));
            }
        }
    }
    std::array<int, 6> chosen{};
    classify_six(red, 0, 0, 0, 0, chosen, sets);
    Counts counts;
    visit(sets, 0, 0, counts, masks);
    if (counts.valid + counts.rejected != (Mask(1) << n)) throw std::logic_error("incomplete coverage");
    return counts;
}
} // namespace extension
