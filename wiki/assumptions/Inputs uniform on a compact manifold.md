---
type: assumption
aliases: [Data on a compact manifold]
summary: Training and test inputs are independent draws from the uniform distribution on one compact manifold of a given dimension.
axis: data
source: "[[bahri2024explaining]]"
locator: "Section 2.2"
review: draft
---

Training and test inputs are drawn independently from the uniform distribution on the same compact $d$-dimensional manifold $\mathcal{M}_d$.

> [!notation]
> - $\mathcal{M}_d$ — the data manifold: the set the inputs are drawn from, of dimension $d$.

```quote
In this section we consider training and test data drawn uniformly from a compact $d$-dimensional manifold, $x\in\mathcal{M}_{d}$, and targets given by some smooth function $y=\mathcal{F}(x)$ on this manifold.
```

## Remarks

- The dimension $d$ of the manifold is the intrinsic dimension of the data, which the source estimates by the input dimension in its teacher-student experiments and by nearest-neighbour distances in trained embeddings for image datasets. It is not in general the dimension of the space the inputs are recorded in.
- What the condition gives: the distance between a test point and the nearest of $n$ training points on a $d$-dimensional manifold falls as $n^{-1/d}$.
- [[Inputs uniform on the unit sphere]] is a case of it.
- That natural data lie near a set of low dimension is the [[manifold hypothesis]]. The condition here is stronger: the inputs lie on the manifold and are uniform on it.
