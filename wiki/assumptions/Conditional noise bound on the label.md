---
type: assumption
summary: The label at each input is the target plus a noise term whose conditional variance is bounded, given the input.
axis: target
source: "[[bietti2021sample]]"
locator: "Section 3, assumption (A4)"
review: draft
---

The data distribution $\rho$ on input-label pairs $(x, y)$ has $\mathbb{E}[y|x] = f^\star(x)$, and the noise around the target has a bounded conditional variance:

$$\mathbb{E}_\rho\bigl[(y - f^\star(x))^2 \,\big|\, x\bigr] \leq \sigma_\rho^2.$$

The bound is on the conditional variance at each input; no distribution beyond boundedness is assumed.

```quote
We consider a supervised learning problem where the data distribution $\rho$ on input-label pairs $(x,y)$ is such that $x\in{\mathbb{S}}^{d-1}$ and $\E[y|x]=f^{*}(x)$ for some target function $f^{*}$in $L^{2}({\mathbb{S}}^{d-1})$. [...] - (A4) problem noise: $\rho$ is such that $\E_{\rho}[(y-f^{*}(x))^{2}|x]\leq\sigma_{\rho}^{2}$.
```

> [!notation]
> - $\rho$ — the data distribution on input-label pairs $(x, y)$.

## Remarks

- [[bietti2021sample]] states this as assumption (A4) of its Theorem 5, one of the four conditions (A1–A4) the theorem holds under.
- [[tahmasebi2023exact]] assumes the same kind of condition in its setup: its noise is conditionally zero-mean with variance at most $\sigma^2$, with conditional mean zero and conditional second moment at most $\sigma^2$ given the input.
- [[Additive label noise with mean zero]] is a stronger condition: there the noise is independent of the inputs and across examples; here only the conditional variance is bounded, and the noise may depend on the input.