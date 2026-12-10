---
type: definition
kind: property
summary: The property of a trained two-layer network that every first-layer weight keeps a non-vanishing squared fraction in the target's index subspace.
source: "[[dandi2023how]]"
locator: "Section 2, and Section 3.3, Theorem 5, equation (17)"
models: ["[[Two-layer network]]"]
about: ["[[Feature learning after one gradient step]]"]
review: draft
---

A trained network has a **non-vanishing captured fraction** on a target when, after training, the [[Captured fraction of a weight|captured fraction]] of every first-layer weight is bounded below by a random variable that does not depend on the dimension and has positive mean: there is a random variable $\Xi$, independent of the dimension $d$, with $\mathbb{E}[\Xi] > 0$, and independent copies $\Xi_1, \dots, \Xi_m$ such that, for every unit $i$,

$$\frac{\lVert \varpi_i \rVert^2}{\lVert w_i \rVert^2} \ge \Xi_i.$$

This is the sense in which a run **learns features** on the target: the weights keep a component along the target's relevant directions, so the features depend on the target and not only on the initialization. A run in which the fraction vanishes for every unit has weights that stay, in the limit, outside those directions, and the network is no better than the random features it started from.

```quote
To outperform the network at initialization (which can be regarded as a kernel method) the network must adapt to the data distribution. Mathematically, this translates to developing correlation in the first layer weights with the target directions $\bm{w}^{\star}_{1},\ldots,\bm{w}^{\star}_{r}$. Our first set of results thus precisely focus on feature learning, i.e. how the subspace

$$V^{\star}\coloneqq\vect({\color[rgb]{0,0,0}\bm{w}^{\star}_{1},\dots,\bm{w}^{\star}_{r}})$$

is learned during training.
```

> [!notation]
> - $q$ — the leap index of the target.
> - $\Xi_i$ — the random lower bound of Theorem 5 for unit $i$ (the source's $X_i$): the squared norm of the target's degree-$q$ tensor contracted with the unit's initial direction, divided by the initial projection to the power $q-1$, with positive mean and independent of the dimension; the captured fraction is bounded below by it, not equal to it in the limit.
> - $\varpi_i$ — the projection of the first-layer weight of unit $i$ onto the target's index subspace.

## Remarks

- The property is the positive side of the batch threshold of [[dandi2023how]] (Theorem 5, equation (17)); the negative side bounds the same fraction from above (Theorem 4, equation (15)).
- The source writes the random variable as `X`; this note writes $\Xi$, because `X` is the matrix of inputs in this wiki's notation.
- It is the criterion that the two results of [[Feature learning after one gradient step]] meet and miss, at and below a batch of the order of the dimension to the leap index.
