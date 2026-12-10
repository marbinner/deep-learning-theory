---
type: definition
kind: object
summary: A parity function on a subset of the input coordinates, with the subset drawn uniformly at random.
axis: target
source: "[[abbe2019provable]]"
locator: "Section 1.1"
review: draft
---

A **random parity target** is a function $p_J:\{+1,-1\}^d\to\{+1,-1\}$ of the form

$$p_J(x)=\prod_{i\in J}x_i,$$

where the support $J$ is a subset of $[d]$ drawn uniformly at random and the learner does not see $J$. The label of an input is its parity over the coordinates in $J$.

```quote
Define the class of all parity functions by $\mathcal{F}=\{p_{s}:s\subseteq[n]\}$, where $p_{s}:\{+1,-1\}^{n}\to\{+1,-1\}$ is such that

$$p_{s}(x)=\prod_{i\in s}x_{i}.$$
```

> [!notation]
> - $J$ — the support of the parity: the set of coordinates whose product is the label.

## Remarks

- The source writes the input dimension as `n`; this wiki writes it $d$.
- The source's theorem is stated for the class of parity functions on a uniformly random subset; the definition here makes the draw of the subset part of the target.
- A parity is efficiently learnable by Gaussian elimination from $d+\Omega(\log d)$ labelled examples, because the parity is a linear function of the coordinates over the field with two elements (Section 1.1). The hardness in the statements that use this target is therefore computational, not statistical.
