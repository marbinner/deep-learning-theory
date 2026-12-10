---
type: definition
kind: object
summary: The sequence of the cost values that a search algorithm has observed after m evaluations, in the order it evaluated them; the performance of the algorithm is a function of it, and so is every quantity the theorems compare.
source: "[[igel2003recent]]"
locator: "Section 2, Preliminaries"
about: ["[[No free lunch theorems]]"]
review: draft
---

Let $A$ be a [[Black-box search algorithm]] that has evaluated the cost function $f$ at the points $x_1, \ldots, x_m$. Its **observed-value sequence** is

$$Y(f, m, A) = \langle f(x_1), f(x_2), \ldots, f(x_m) \rangle ,$$

the sequence of the cost values in the order they were evaluated. The performance of the algorithm after $m$ evaluations is a function of it, and so is every quantity the theorems compare.

> [!notation]
> - $A$ — a black-box search algorithm; the source writes algorithms `$a$` and `$b$`.
> - $Y$ — the observed-value sequence; the source writes it `$Y(f,m,a)$`, with `m` the number of evaluations.

```quote
The performance of an algorithm $a$ after $m$ iterations with respect
to a function $f$ depends only on the sequence
$Y(f,m,a)=\left<f(x_{1}),f(x_{2}),\dots,f(x_{m})\right>$ of cost-values,
the algorithm has produced.
```

## Remarks

- The observed-value sequence is what a No Free Lunch theorem makes identical in law across algorithms: [[Averaged over all functions of a finite search space, every algorithm has the same performance distribution]] states the equality for the law of $Y(f, m, A)$ itself.
- The algorithm's internal randomness, if it has any, is not part of the sequence; the equality in the theorem holds for the distribution over sequences induced by that randomness.