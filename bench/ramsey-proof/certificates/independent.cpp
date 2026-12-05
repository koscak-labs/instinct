// Independent verifier for the canonical certificate JSON. C++17 standard library only.
#include <algorithm>
#include <cctype>
#include <fstream>
#include <iostream>
#include <set>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

struct Graph {
    int n = 0;
    int red_order = 0;
    int blue_order = 0;
    std::vector<std::pair<int, int>> edges;
};

// The interchange schema uses literal ASCII field names and decimal unsigned integers.
class Reader {
    std::istream& in;
    char peek() {
        in >> std::ws;
        return static_cast<char>(in.peek());
    }
    void take(char c) {
        if (peek() != c) throw std::invalid_argument("unexpected token");
        in.get();
    }
    int number() {
        peek();
        int v = 0;
        if (!std::isdigit(in.peek())) throw std::invalid_argument("expected unsigned integer");
        if (in.peek() == '0') {
            in.get();
            return 0;
        }
        while (std::isdigit(in.peek())) {
            v = v * 10 + (in.get() - '0');
            if (v > 256) throw std::invalid_argument("integer exceeds checker limit");
        }
        return v;
    }
    std::string key() {
        take('"');
        std::string s;
        if (!std::getline(in, s, '"')) throw std::invalid_argument("unterminated key");
        take(':');
        return s;
    }
    void edges(Graph& g) {
        take('[');
        if (peek() != ']') {
            for (;;) {
                take('[');
                int a = number();
                take(',');
                int b = number();
                take(']');
                std::pair<int, int> edge{a, b};
                if (a >= b || (!g.edges.empty() && g.edges.back() >= edge))
                    throw std::invalid_argument("expected ordered distinct edges");
                g.edges.push_back(edge);
                if (peek() != ',') break;
                take(',');
            }
        }
        take(']');
    }
public:
    explicit Reader(std::istream& stream) : in(stream) {}
    Graph parse() {
        Graph graph;
        std::set<std::string> seen;
        take('{');
        for (;;) {
            auto k = key();
            if (!seen.insert(k).second) throw std::invalid_argument("duplicate field");
            if (k == "n") graph.n = number();
            else if (k == "red_clique") graph.red_order = number();
            else if (k == "blue_near_clique") graph.blue_order = number();
            else if (k == "red_edges") edges(graph);
            else throw std::invalid_argument("unknown field");
            if (peek() != ',') break;
            take(',');
        }
        take('}');
        in >> std::ws;
        if (!in.eof() || seen.size() != 4 || graph.n < 1 || graph.red_order < 2 || graph.blue_order < 3)
            throw std::invalid_argument("invalid graph schema");
        for (auto [a, b] : graph.edges) {
            if (b >= graph.n) throw std::invalid_argument("vertex outside graph");
        }
        return graph;
    }
};

using Matrix = std::vector<std::vector<bool>>;

// Enumerate subsets in increasing order. Each new pair contributes exactly once
// to the count of disallowed edges. This count can only increase as a set grows.
bool find_subset(const Matrix& red, int size, bool want_red, int bad_edges_left,
                 int start, std::vector<int>& chosen) {
    int remaining = size - static_cast<int>(chosen.size());
    if (remaining == 0) return true;
    for (int v = start; v + remaining <= static_cast<int>(red.size()); ++v) {
        int budget = bad_edges_left;
        for (int u : chosen) budget -= (red[u][v] != want_red);
        if (budget < 0) continue;
        chosen.push_back(v);
        if (find_subset(red, size, want_red, budget, v + 1, chosen)) return true;
        chosen.pop_back();
    }
    return false;
}

#include "extension_count.hpp"
#include "scaffold_count.hpp"

int main(int argc, char** argv) {
    try {
        const bool extend = argc == 3 && std::string(argv[1]) == "--extend";
        const bool scaffold_mode = argc == 3 && std::string(argv[1]) == "--scaffolds";
        if (!extend && !scaffold_mode && argc != 2) throw std::invalid_argument("usage: independent [--extend|--scaffolds] GRAPH.json");
        std::ifstream input(argv[argc - 1]);
        if (!input) throw std::invalid_argument("unable to open input");
        Graph graph = Reader(input).parse();
        Matrix red(graph.n, std::vector<bool>(graph.n, false));
        for (auto [a, b] : graph.edges) red[a][b] = red[b][a] = true;
        for (bool want_red : {true, false}) {
            std::vector<int> chosen;
            int order = want_red ? graph.red_order : graph.blue_order;
            if (!find_subset(red, order, want_red, want_red ? 0 : 1, 0, chosen)) continue;
            std::cout << "{\"valid\":false,\"forbidden\":\"" << (want_red ? "red_clique" : "blue_near_clique")
                      << "\",\"vertices\":[";
            for (std::size_t i = 0; i < chosen.size(); ++i) std::cout << (i ? "," : "") << chosen[i];
            std::cout << "]}\n";
            return 1;
        }
        if (extend || scaffold_mode) {
            if (graph.red_order != 4 || graph.blue_order != 7)
                throw std::invalid_argument("extension check requires (K4, K7-e)");
            if (scaffold_mode) {
                scaffold::run(red);
                return 0;
            }
            auto counts = extension::enumerate(red);
            std::cout << "{\"base_order\":" << graph.n << ",\"valid_extensions\":" << counts.valid
                      << ",\"invalid_extensions\":" << counts.rejected << ",\"prefixes_visited\":" << counts.nodes << "}\n";
            return 0;
        }
        std::cout << "{\"valid\":true,\"n\":" << graph.n << ",\"red_edges\":" << graph.edges.size() << "}\n";
        return 0;
    } catch (const std::invalid_argument& error) {
        std::cout << "{\"error\":\"" << error.what() << "\"}\n";
        return 2;
    }
}
