---
type: definition
kind: object
summary: "Four Gaussian clusters around two orthogonal unit vectors and their negatives, where opposite clusters share a class, so that no linear rule separates the classes."
axis: [data, target]
source: "[[benarous2022highdimensional]]"
locator: "Section 5.1"
models: ["[[XOR Gaussian mixture]]"]
review: draft
---

Let $\mu_1$ and $\mu_2$ be orthogonal unit vectors in $\mathbb{R}^d$ and let $\gamma > 0$. An example of the **exclusive-or Gaussian mixture** has a class $y \in \{0, 1\}$ with equal probability. The input is a Gaussian vector with covariance $\gamma^{-1} I_d$. Its mean is $\mu_1$ or $-\mu_1$ with equal probability if $y = 1$, and $\mu_2$ or $-\mu_2$ with equal probability if $y = 0$.

```quote
Suppose that we are given i.i.d. samples of the form $Y=(y,X)$, where $y$ is $Ber(1/2)$ and $X$ has the following distribution: if $y=1$ then $X$ is a $\nicefrac{{1}}{{2}}$-$\nicefrac{{1}}{{2}}$ mixture of $\mathcal{N}(\mu,I/{\lambda})$ and $\mathcal{N}(-\mu,I/{\lambda})$ and if $y=0$ it is a $\nicefrac{{1}}{{2}}$-$\nicefrac{{1}}{{2}}$ mixture of $\mathcal{N}(\nu,I/{\lambda})$ and $\mathcal{N}(-\nu,I/{\lambda})$, where $\lambda>0$, and $\mu,\nu$ are orthogonal unit vectors.
```

> [!notation]
> - $\mu_1$, $\mu_2$ — the two orthogonal unit vectors around which, and around whose negatives, the clusters lie.
> - $\gamma$ — the signal-to-noise ratio: the inverse of the variance of the noise in each coordinate.

## Remarks

- The classes are not linearly separable, however large $\gamma$ is. A two-layer ReLU network with four hidden units can represent the best rule (Section 5.1).
- [[XOR data (definition)]] is the same problem without noise, on four points.
- The source writes the vectors as `μ` and `ν` and the signal-to-noise ratio as `λ`, which is the strength of a penalty in this wiki.
