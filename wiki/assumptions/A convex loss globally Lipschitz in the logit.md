---
type: assumption
summary: The per-example loss is convex and globally Lipschitz in the scalar logit, finite at logit zero, and the expected risk is bounded below uniformly over widths.
axis: objective
source: "[[baturin2026approximation]]"
locator: "Assumption 3.1"
review: draft
---

For almost every label $y$ in the support of the data distribution, the map $u \mapsto \ell(y, u)$ from the scalar logit $u$ to the per-example loss is convex and globally $G$-Lipschitz, for the same finite constant $G$. Moreover, $\mathbb{E}|\ell(y, 0)| < \infty$, and there is a finite constant $\underline{R}$ such that the expected data loss $R_m(W^{(1)}, \beta)$ of every width $m$ and every network of [[One-hidden-layer ReLU network with a bounded first layer and an L1-penalized readout]] is at least $\underline{R}$.

```quote
The second moment of $X$ is finite, and $\mathbb{E}[\left\lvert\mathcal{L}(Y,0)\right\rvert]<\infty$. For $P_{Y}$-almost every $y$, the map $u\mapsto\mathcal{L}(y,u)$ is convex and $L$-Lipschitz, with the same finite constant $L$. There is a finite constant $\underline{R}$ such that

$$R_{m}(W,\theta)\geq\underline{R}$$

for every width $m$ and every $(W,\theta)\in\mathcal{W}_{m}$.
```

> [!notation]
> - $u$ — the scalar logit fed to the per-example loss.
> - $G$ — the Lipschitz constant of the per-example loss in the logit; the source writes it `L`.

## Remarks

- The first sentence of the source's Assumption 3.1 also requires the inputs to have finite second moment; that condition is recorded separately as [[Finite second moment of the data distribution]].
- The source notes that binary cross-entropy with a scalar logit is an example, with $G = 1$, while the quadratic loss is not globally Lipschitz and is therefore excluded (Section 3).
- The uniform lower bound is on the expected data loss without the $\ell_1$ penalty; the source uses it to bound the readout norm inside a sublevel set through the penalty.
