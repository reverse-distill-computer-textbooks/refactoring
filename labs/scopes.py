"""Split Phase lab: choose a synthetic scope, then look up its display name."""
from itertools import product

def select(scheduled, task, running):
    return next((scope for scope in (scheduled, task, running) if scope is not None), None)

def render(scope, names):
    return names[scope] if scope is not None else "<unresolved>"

def reference(scheduled, task, running, names):
    answer = "<unresolved>"
    for scope in (running, task, scheduled):
        if scope is not None:
            answer = names[scope]
    return answer

if __name__ == "__main__":
    cases = misses = 0
    for a,b,c in product((None,0,1), repeat=3):
        for names in (("alpha","beta"), ("shared","shared")):
            answer = reference(a,b,c,names)
            assert render(select(a,b,c),names) == answer
            misses += render(c,names) != answer
            cases += 1
    assert select(0,1,1) == 0
    assert (cases,misses) == (54,24)
    print(f"scope combinations: {cases}")
    print(f"running-only mutation mismatches: {misses}")
