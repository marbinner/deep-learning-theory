---
type: definition
kind: object
summary: A predictor from representations to class scores whose every component is a polynomial of degree at most N in the representation coordinates.
axis: architecture
source: "[[quirke2025slowing]]"
locator: "Definition 2.1"
review: draft
---

A **degree-$N$ polynomial predictor** is a function $g \colon \mathbb{R}^d \to \mathbb{R}^k$ whose $j$-th component is a polynomial of degree at most $N$ in the coordinates of $x$, with its output read as class scores. The class of such predictors contains the affine predictors of [[Linear guardedness]].

```quote
A degree $N$ polynomial predictor is a function $\eta:\mathbb{R}^{d}\rightarrow\mathbb{R}^{k}$, where the $j$th component of $\eta(\boldsymbol{x})$ is a polynomial of degree $N$ in the components of $\boldsymbol{x}$, and is interpreted as the likelihood that $\boldsymbol{x}$ is a member of class $j$.
```

> [!notation]
> - $g$ — a degree-$N$ polynomial predictor from representations to class scores.
> - $N$ — the maximum degree of the polynomial predictor.

## Remarks

- The source writes the predictor as `\eta(\boldsymbol{x})`; this note writes $g$ because the wiki reserves $\eta$ for the learning rate. The source's Einstein-summation formula sums terms of orders $1$ to $N$ with a bias term.
- The definition describes the predictor class against which the erasure results of [[quirke2025slowing]] guard; it is a function class, recorded on the architecture axis.
