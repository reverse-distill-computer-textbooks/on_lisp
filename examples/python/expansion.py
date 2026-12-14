"""Compare a once-only expansion with a duplicated operand.
User variables have string keys; fresh generated bindings have integer keys.
The AST is constructed locally, and no host-language evaluator is used.
"""
import sys

def run(ast, env, trace):
    op, *args = ast
    match op:
        case "var":
            return env[args[0]]
        case "read":
            trace.append(args[0])
            return env[args[0]]
        case "add":
            return sum(run(child, env, trace) for child in args)
        case "let":
            key, value, body = args
            return run(body, env | {key: run(value, env, trace)}, trace)
    raise ValueError(op)

class Expander:
    def __init__(self):
        self.next_id = 0

    def twice(self, expr):
        key = self.next_id
        self.next_id += 1
        ref = ("var", key)
        return ("let", key, expr, ("add", ref, ref))

def trial(value, name):
    expr = ("read", name)
    e = Expander()
    trace = []
    result = run(e.twice(e.twice(expr)), {name: value}, trace)
    assert (result, trace) == (4 * value, [name])
    trace.clear()
    assert run(("add", expr, expr), {name: value}, trace) == 2 * value
    assert trace == [name, name]

if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        for n in range(-32, 33):
            for name in ("temp", "0", "1", "x"):
                trial(n, name)
        print("260 nested expansion comparisons passed.")
    else:
        trace = []
        result = run(Expander().twice(("read", "temp")), {"temp": 7}, trace)
        print(f"value={result} reads={len(trace)}")
