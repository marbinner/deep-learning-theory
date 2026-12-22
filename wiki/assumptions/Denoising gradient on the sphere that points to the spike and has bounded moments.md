---
type: assumption
axis: [data, architecture]
summary: The population denoising loss of a single-neuron denoiser decreases towards the planted direction at every positive correlation, and the noise of its gradient has bounded moments.
source: "[[bardone2026theory]]"
locator: "Section 4.1, Assumptions 4.1 and 4.2"
review: draft
---

Let $\alpha = v^\top w$ be the correlation of the unit weight vector $w$ of a denoiser with the planted direction $v$. The activation and the data are such that

- the gradient on the sphere of the population denoising loss, as a function of $\alpha$, is strictly negative for every $\alpha \in (0, 1)$, so that descent increases the correlation from any positive start;
- the difference between the gradient on one example and its mean has a second moment along $v$ that is bounded by a constant $C$, and a moment of order $4 + \varepsilon$ of its norm that is at most $C d^{(4+\varepsilon)/2}$, for some $\varepsilon > 0$, uniformly over $w$ on the sphere.

```quote
$\sigma$ and $\mathbb{P}$ are such that $\nabla_{\mathrm{sph}}\mathcal{L}(\alpha)$ is strictly negative for all $\alpha\in(0,1)$
```

> [!notation]
> - $\alpha$ — the correlation of the weight vector with the planted direction, $\alpha = v^\top w$.
> - $v$ — the planted unit direction.
> - $C$ — a positive constant that does not depend on the dimension.
> - $\varepsilon$ — a positive constant.

## Remarks

- The source calls the first part essential and the second technical. The first joins the data and the activation, because the sign of the gradient depends on the Hermite coefficients of both.
- These are the conditions of [[benarous2021online]] for online SGD on the sphere, stated for the gradient and not for the loss (Appendix B.5 of the source).
