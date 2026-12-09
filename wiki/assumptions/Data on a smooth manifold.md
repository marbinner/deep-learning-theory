---
type: assumption
summary: Training and test inputs are drawn from one compact manifold, the target is a smooth function on it, the model, the target and the loss are Lipschitz, and the model interpolates the training data.
axis: [data, target, architecture, objective]
source: "[[bahri2024explaining]]"
locator: "Section 2.2 and Theorems 2 and 3"
review: draft
---

Training and test inputs are drawn independently from the uniform distribution on the same compact $d$-dimensional manifold $\mathcal{M}_d$. The labels are $y = f^\star(x)$ for a function $f^\star$ on the manifold. The model $f$, the target $f^\star$ and the loss $\ell$ are Lipschitz, and the loss vanishes when the model equals the target. In the version of the assumption used for the dataset size, the model interpolates the training data: $f(x_i) = y_i$ for every training point.

> [!notation]
> - $\mathcal{M}_d$ — the data manifold: the set the inputs are drawn from, of dimension $d$.

## Remarks

- The dimension $d$ of the manifold is the intrinsic dimension of the data, which the source estimates by the input dimension in its teacher-student experiments and by nearest-neighbour distances in trained embeddings for image datasets. It is not in general the dimension of the space the inputs are recorded in.
- The assumption is what turns the nearest-neighbour distance between a test point and the training set into a bound on the loss: on a $d$-dimensional manifold that distance falls as $n^{-1/d}$.
- Interpolation is essential to the dataset version: the argument compares the model with the target at the nearest training point, where the two agree. Without interpolation the bound would need a term for the training error.
