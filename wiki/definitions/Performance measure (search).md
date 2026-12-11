---
type: definition
kind: quantity
summary: A function that maps the sequence of cost values a search algorithm has observed to a real number; it measures how well the algorithm performed.
source: "[[igel2003recent]]"
locator: "Section 2, Preliminaries"
about: ["[[No free lunch theorems]]"]
review: draft
---

A **performance measure** is a function $c$ that maps the [[Observed-value sequence]] $Y(f, m, A)$ to a real number. For example, in the minimization of a cost function, the measure that returns the smallest cost value in the sequence measures how well the algorithm did after $m$ evaluations.

> [!notation]
> - $c$ — a performance measure: a function of the observed-value sequence. The source writes it `$c$`.

```quote
Let the function $c$ denote a performance
measure mapping sequences of cost-values to the real numbers. For
example, in the case of function minimization a performance measure
that returns the minimum cost-value in the sequence could be a
reasonable choice.
```

## Remarks

- The No Free Lunch theorems compare algorithms through every performance measure at once: [[Averaged over all functions of a finite search space, every algorithm has the same performance distribution]] states the equality of the law of the observed-value sequence, from which the equality of the distribution of $c(Y(f,m,A))$ follows for every measurable $c$.
- The measure is a function of the observed values alone; the identity of the target function and the points the algorithm chose do not enter. Two algorithms that observe the same sequence have the same performance under every measure.