---
type: assumption
summary: The training examples are drawn independently and identically distributed from the data distribution, the standing assumption of the bounds that hold over the draw of the sample.
axis: data
source: "[[dziugaite2017computing]]"
locator: "Section 2"
title: "Training set drawn independently from the data distribution"
review: draft
---

The training set $S$ is a collection of $n$ examples drawn independently and identically distributed from a fixed distribution $\mathcal{D}$ over inputs and labels.

```quote
We will assume that the training examples are i.i.d. samples from some $\mu\in\mathcal{M}$.
```

## Remarks

- The source writes the distribution with a Greek letter and the sample with a subscript; here it is $\mathcal{D}$ and $S$ to match the wiki's notation.
- This is the assumption [[dziugaite2017computing]] state in Section 2 for their PAC-Bayes bound: the training examples are i.i.d. samples from the data distribution.
