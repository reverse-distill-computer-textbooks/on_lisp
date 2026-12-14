"""Finite choice: proper three-colorings of a small undirected graph."""
from itertools import product
import sys

def solve(n, edges):
    """Edges must be pairs a < b with endpoints in 0..n."""
    path = []
    def visit():
        i = len(path)
        if i == n:
            yield tuple(path)
            return
        for color in range(3):
            if any(b == i and path[a] == color for a, b in edges):
                continue
            path.append(color)
            yield from visit()
            path.pop()
    yield from visit()

def checks():
    for n in range(6):
        pairs = [(a, b) for b in range(n) for a in range(b)]
        for mask in range(1 << len(pairs)):
            edges = [pair for i, pair in enumerate(pairs) if mask >> i & 1]
            expect = [c for c in product(range(3), repeat=n)
                      if all(c[a] != c[b] for a, b in edges)]
            assert list(solve(n, edges)) == expect
    print("1100 graphs matched brute force.")

if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        checks()
    else:
        answers = list(solve(3, [(0, 1), (0, 2), (1, 2)]))
        first = "".join(map(str, answers[0]))
        print(f"triangle: {len(answers)} colorings; first={first}")
