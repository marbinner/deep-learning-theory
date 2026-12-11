---
type: definition
kind: procedure
summary: An algorithm that evaluates the cost function at points it chooses one at a time, choosing each next point from the points and cost values seen so far, and never evaluating the same point twice.
source: "[[igel2003recent]]"
locator: "Section 2, Preliminaries"
axis: algorithm
about: ["[[No free lunch theorems]]"]
review: draft
---

A **black-box search algorithm** $A$ evaluates the cost function $f$ at points of the search space $\mathcal{X}$ one at a time, and chooses the next point from the history of prior evaluations: after $m$ steps it has the sequence $T_m = \langle (x_1, f(x_1)), \ldots, (x_m, f(x_m)) \rangle$ of distinct points and their cost values, and maps $T_m$ to a new point $x_{m+1}$ that is not among $x_1, \ldots, x_m$. It is **non-repeating**: no point is evaluated twice. No assumption is made on how the choice is made; the source states that its theorems hold for any two algorithms, deterministic or stochastic ([[igel2003recent]], lines 132-134).

> [!notation]
> - $A$ — a black-box search algorithm; the source writes algorithms `$a$` and `$b$`.
> - $T_m$ — the history of the first $m$ evaluations: the pairs of points visited and their cost values.

```quote
NFL-theorems are concerned with non-repeating black-box search
algorithms (referred to as algorithms) that choose
a new exploration point in the search space depending on the
history of prior explorations: [...] An algorithm $a$ appends a pair $(x_{m+1},f(x_{m+1}))$ to this
sequence by mapping $T_{m}$ to a new point $x_{m+1}$, $\forall{i}:\,x_{m+1}\not=x_{i}$.
```

## Remarks

- The definition fixes the `algorithm` part of the setup: everything an algorithm does beyond the cost values it has seen is its own, and a No Free Lunch theorem compares algorithms on the strength of this definition alone.
- Non-repetition is part of the setting of the NFL theorems for search: [[igel2003recent]] requires of its algorithms that no point be evaluated twice, and [[wolpert2020nfl]] only considers points outside the data set already seen; [[alabert2014nfl]] allow an algorithm to sample any points of the continuum, and their definition does not forbid a repeat (line 165 says only that one may assume it); their open questions ask for algorithms that may sample the same point twice when the function is noisy (lines 735-739).
- The definition is phrased for a finite search space, as in [[Search space and cost function]]; [[alabert2014nfl]] state it for $f$ on the interval $[0,1]$ with real cost values.