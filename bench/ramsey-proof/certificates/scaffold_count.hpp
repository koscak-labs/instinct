// Specialized proof experiment for the two 18-vertex circulant blocks of Exoo.
namespace scaffold {
using extension::Mask;

Matrix induced(const Matrix& original, const std::vector<int>& deleted) {
    std::vector<int> keep;
    for (int i = 0; i < 36; ++i)
        if (std::find(deleted.begin(), deleted.end(), i) == deleted.end()) keep.push_back(i);
    Matrix base(keep.size(), std::vector<bool>(keep.size(), false));
    for (std::size_t i = 0; i < keep.size(); ++i)
        for (std::size_t j = 0; j < keep.size(); ++j) base[i][j] = original[keep[i]][keep[j]];
    return base;
}

std::vector<int> rotate(std::vector<int> deleted, int offset) {
    for (int& v : deleted) v = (v / 18) * 18 + (v + offset) % 18;
    std::sort(deleted.begin(), deleted.end());
    return deleted;
}

struct CandidateCounts { unsigned long long tested = 0, valid = 0; };

// Draw spoke masks WITH replacement, and try every coloring among new vertices.
// Sorted mask indices quotient only the labeling of the new vertices.
void combine(const Matrix& base, const std::vector<Mask>& choices, int fresh,
             std::size_t from, std::vector<Mask>& spokes, CandidateCounts& counts) {
    if (static_cast<int>(spokes.size()) < fresh) {
        for (std::size_t i = from; i < choices.size(); ++i) {
            spokes.push_back(choices[i]);
            combine(base, choices, fresh, i, spokes, counts);
            spokes.pop_back();
        }
        return;
    }
    int n = static_cast<int>(base.size());
    Matrix candidate = base;
    for (auto& row : candidate) row.resize(n + fresh, false);
    candidate.resize(n + fresh, std::vector<bool>(n + fresh, false));
    for (int i = 0; i < fresh; ++i)
        for (int v = 0; v < n; ++v)
            candidate[v][n + i] = candidate[n + i][v] = spokes[i] & (Mask(1) << v);
    int internal_choices = 1 << (fresh * (fresh - 1) / 2);
    for (int bits = 0; bits < internal_choices; ++bits) {
        int bit = 0;
        for (int j = 1; j < fresh; ++j)
            for (int i = 0; i < j; ++i)
                candidate[n + i][n + j] = candidate[n + j][n + i] = (bits >> bit++) & 1;
        ++counts.tested;
        std::vector<int> chosen;
        if (find_subset(candidate, 4, true, 0, 0, chosen)) continue;
        if (find_subset(candidate, 7, false, 1, 0, chosen)) continue;
        ++counts.valid;
    }
}

void report(const Matrix& original, const std::vector<int>& deleted) {
    for (int offset = 1; offset < 18; ++offset) {
        if (rotate(deleted, offset) < deleted) return;
    }
    Matrix base = induced(original, deleted);
    std::vector<Mask> choices;
    extension::enumerate(base, &choices);
    // Positive control: recovering the original deleted vertices requires all
    // their actual spoke patterns to survive the independent enumeration.
    for (int removed : deleted) {
        Mask original_spokes = 0;
        int bit = 0;
        for (int v = 0; v < 36; ++v) {
            if (std::find(deleted.begin(), deleted.end(), v) != deleted.end()) continue;
            if (original[removed][v]) original_spokes |= Mask(1) << bit;
            ++bit;
        }
        if (std::find(choices.begin(), choices.end(), original_spokes) == choices.end())
            throw std::logic_error("failed to recover a published vertex");
    }
    std::vector<Mask> spokes;
    CandidateCounts recoveries;
    combine(base, choices, 36 - static_cast<int>(base.size()), 0, spokes, recoveries);
    if (!recoveries.valid) throw std::logic_error("failed to reconstruct a valid 36-vertex coloring");
    CandidateCounts counts;
    combine(base, choices, 37 - static_cast<int>(base.size()), 0, spokes, counts);
    std::cout << "{\"deleted\":[";
    for (std::size_t i = 0; i < deleted.size(); ++i) std::cout << (i ? "," : "") << deleted[i];
    std::cout << "],\"single_spokes\":" << choices.size() << ",\"tested\":" << counts.tested
              << ",\"valid\":" << counts.valid << ",\"recovered36\":" << recoveries.valid << "}\n";
}

void run(const Matrix& original) {
    if (original.size() != 36) throw std::invalid_argument("expected paired 18-vertex blocks");
    auto next = [](int v) { return v / 18 * 18 + (v + 1) % 18; };
    for (int i = 0; i < 36; ++i)
        for (int j = 0; j < 36; ++j)
            if (original[i][j] != original[next(i)][next(j)]) throw std::invalid_argument("block rotation is not an automorphism");
    for (int i = 0; i < 36; ++i) {
        report(original, {i});
        for (int j = i + 1; j < 36; ++j) report(original, {i, j});
    }
}
} // namespace scaffold
