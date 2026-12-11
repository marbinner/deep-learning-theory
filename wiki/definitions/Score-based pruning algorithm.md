---
type: definition
kind: procedure
summary: A pruning algorithm that keeps the examples with the smallest values of a score function.
axis: data
source: "[[ayed2023data]]"
locator: "Definitions 4 and 5"
review: draft
---

A **score-based pruning algorithm** is a [[Data pruning algorithm|data pruning algorithm]] whose choice is fixed by a **score function** $s$, a function from examples to the real numbers: at compression level $r$ it keeps the $n_{\mathrm{prune}}$ examples with the smallest values of $s$. The score function is **adapted** when it is continuous and no value is attained on a set of examples of positive measure.

> [!notation]
> - $s$ — the score function: the smaller its value on an example, the more important the example.

```quote
Let $\mathcal{A}$ be a data pruning algorithm. We say that $\mathcal{A}$ is a score-based pruning algorithm (SBPA) if there exists a function $g:\mathcal{D}\to\mathbb{R}$ such that for all $Z\in\mathcal{C},\,r\in(0,1)$, we have that $\mathcal{A}(Z,r)=\{z\in Z,\textup{s.t. }g(z)\leq g^{r|Z|}\},$ where $g^{r|Z|}$ is $(r|Z|)^{th}$ order statistic of the sequence $(g(z))_{z\in Z}$ (first order statistic being the smallest value). The function $g$ is called the score function.

[...]

Let $g$ be a score function corresponding to some pruning algorithm $\mathcal{A}$. We say that $g$ is an adapted score function if $g$ is continuous and for any $c\in g({\cal D}):=\{g(z),z\in\mathcal{D}\}$, we have $\lambda(g^{-1}(\{c\}))=0$, where $\lambda$ is the Lebesgue measure on $\mathcal{D}$.
```

## Remarks

- The convention that small scores are kept is the source's. A paper that keeps the examples with the largest score defines the same class with the score negated.
- The source writes the score function as `g`; this note writes $s$, because `g` is the stochastic gradient on the pages that also use [[Stochastic gradient descent (definition)|stochastic gradient descent]].
- The adapted condition rules out a score with a jump, and a score that is constant on a set of positive measure, so that the retained set is a well-defined region of the data space in the limit of many examples.
- The score may be computed from the labels, as with an error norm, or from the inputs alone, as with a distance to a cluster centre. [[sorscher2022beyond]] calls both a **pruning metric**.
