---
type: result
summary: Under a restricted isometry property of order 2r with constant below sqrt(2)-1, the minimum l1-norm interpolator recovers every r-sparse signal exactly from noiseless linear measurements.
rigor: proved
kind: theorem
provenance: published
source: "[[kutyniok2013theory]]"
locator: "Theorem 3.4"
about: ["[[Compressed sensing]]"]
assumes: ["[[The target signal is r-sparse]]", "[[Restricted isometry property of the design matrix]]", "[[Minimum l1-norm interpolator]]"]
independent-of: [architecture, initialization, objective]
review: draft
---

Let the target signal $\theta^\star \in \mathbb{R}^d$ be $r$-sparse, and let the design matrix $X \in \mathbb{R}^{n \times d}$ with $n<d$ (fewer measurements than coordinates) satisfy the [[Restricted isometry property of the design matrix|restricted isometry property]] of order $2r$ with constant $\varepsilon < \sqrt{2} - 1$. Let $y = X \theta^\star$ be the measurements and let $\hat\theta$ be the solution of [[Minimum l1-norm interpolator|minimum $\ell_1$-norm interpolation]] for $X$ and $y$. Then

$$\hat\theta = \theta^\star .$$

```quote
Let $A$ be an $m\times n$ matrix which satisfies the RIP of order
$2k$ with $\delta_{2k}<\sqrt{2}-1$. Let $x\in\mathbb{R}^{n}$, and let
$\hat{x}$ be a solution of the associated ($P_{1}$) problem. Then

$$\|x-\hat{x}\|_{2}\leq C\cdot\Big(\frac{\sigma_{k}(x)_{1}}{\sqrt{k}}\Big)$$

for some constant $C$ dependent on $\delta_{2k}$.
```

## Proof

The survey states this as Theorem 3.4 and cites Candès (2008) and Cohen, Dahmen and DeVore (2009) for the proof; it does not reproduce the proof. For an $r$-sparse signal the best $r$-term approximation error in the quoted bound is zero, which gives $\hat\theta = \theta^\star$.

## Remarks

- The source writes the measurement matrix as `A` with `m` rows and `n` columns, the signal dimension as `n`, the sparsity as `k`, and the restricted isometry constant as `\delta_{2k}`. This note writes the design matrix $X$, the source's matrix scaled by $\sqrt{n}$, with $n$ rows and $d$ columns, the sparsity $r$, and the constant $\varepsilon$, so that the two forms of the restricted isometry condition agree after division by the number of rows.
- The quoted theorem is more general than the statement above: for an arbitrary vector $\theta \in \mathbb{R}^d$ it bounds $\lVert \theta - \hat\theta \rVert_2$ by a constant depending on the restricted isometry constant times the $\ell_1$ norm of the error of the best $r$-sparse approximation of $\theta$, divided by $\sqrt r$. When $\theta$ is $r$-sparse that error is zero.
- The guarantee is deterministic: the condition is on the matrix $X$, and the theorem has no probability of failure. It does not say that a random matrix satisfies the condition; that is a separate statement.
