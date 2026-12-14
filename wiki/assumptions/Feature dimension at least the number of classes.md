---
type: assumption
summary: The dimension of the last-layer feature space is at least the number of classes, and strictly larger for the landscape result.
axis: architecture
source: "[[zhu2021geometric]]"
locator: "Theorem 3.1 and Theorem 3.2"
assumes: ["[[Unconstrained last-layer features]]"]
review: draft
---

The dimension $m$ of the last-layer feature space of the [[Unconstrained last-layer features|unconstrained last-layer features]] is at least the number of classes $C$. The strict-saddle result of [[zhu2021geometric]] additionally requires $m > C$.

```quote
Assume that the feature dimension $d$ is no smaller than the number of classes $K$, i.e. $d\geq K$, and the number of training samples in each class is balanced, $n=n_{1}=\cdots=n_{K}$. [...] Assume that the feature dimension is larger than the number of classes, $d>K$, and the number of training samples in each class is balanced $n=n_{1}=\cdots=n_{K}$. [...]

The requirement that $d\geq K$ is necessary for Theorem 3.1 to hold, simply because $K$ vectors in $\mathbb{R}^{d}$ cannot form a $K$-Simplex ETF if $K>d$.
```

## Remarks

The source defines a simplex equiangular tight frame as an orthonormal embedding of the standard $C$-point frame in $\mathbb{R}^m$, which requires $m \ge C$; this, not equiangularity, is why the theorem assumes $m \ge C$. Equal pairwise angles alone need only dimension $C-1$: the vertices of a regular simplex centred at the origin are $C$ equiangular vectors in $\mathbb{R}^{C-1}$. In a ResNet the feature dimension is usually much larger than the number of classes; [[zhu2021geometric]] report that with $m = C$ neural collapse persists and the training and test accuracy is on par with that of a larger feature dimension. The source writes the feature dimension as `d` and the number of classes as `K`.
