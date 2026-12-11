---
type: definition
kind: property
summary: "A configuration of tokens is clustered at a threshold when every pair of tokens has inner product above it, and the tokens of a flow cluster when they converge to a single point."
source: "[[geshkovski2025mathematical]]"
locator: "Section 4.2, before Eq. (4.2)"
review: draft
---

A configuration of $N$ tokens $z_1, \dots, z_N$ on the unit sphere is **$\alpha$-clustered** at a threshold $\alpha \in [0, 1)$ when every pair of tokens has inner product above $\alpha$: $\langle z_i, z_j \rangle > \alpha$ for all $i, j \in [N]$. The tokens of a flow **cluster**, or converge to a single cluster, when there is a point $x^\star$ on the sphere such that $x_i(t) \to x^\star$ for every $i \in [N]$ as $t \to \infty$.

> [!notation]
> - $\alpha$ — the threshold of the clustering: a number in $[0, 1)$.
> - $N$ — the number of tokens, the particles of the flow. The source writes `n`, which this wiki reserves for the number of training examples.
> - $z$ — a token position: a unit vector on the sphere.

```quote
For $\alpha\in[0,1)$, we say that a set formed from $n$ points $z_{1},\ldots,z_{n}\in(\mathbb{S}^{d-1})^{n}$ is $\alpha$–clustered if for any $i,j\in[n]$, $\langle z_{i},z_{j}\rangle>\alpha$ holds.
```

## Remarks

- The two notions are related by compactness: a flow clusters in the second sense exactly when, for every $\alpha < 1$, its tokens are $\alpha$-clustered at all times past some time. The source uses the first notion in its proofs and states its theorems in the second.
- On the sphere the inner product of two unit vectors is $\cos$ of the angle between them, so a configuration is $\alpha$-clustered when all its tokens lie in a spherical cap of angular radius $\arccos \alpha$ around each of them.
