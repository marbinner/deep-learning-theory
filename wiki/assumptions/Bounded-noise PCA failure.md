---
type: assumption
summary: "The coordinate noise variance has a finite upper endpoint and satisfies two edge conditions that make the PCA failure persist at every fixed sample complexity."
axis: data
source: "[[medina2026hidden]]"
locator: "Assumption E.1 (A3)"
review: draft
---

In addition to the Gaussian and variance-law conditions of [[Gaussian latent spike and coordinate noise in the heteroskedastic spiked model]], the noise variance $\gamma$ has a finite essential supremum $\gamma_+$ and

$$\beta\,\mathbb{E}_\gamma\frac{1}{\gamma_+ - \gamma} < 1, \qquad \mathbb{E}_\gamma\frac{\gamma^2}{(\gamma_+ - \gamma)^2} = \infty .$$

The first condition excludes a separated population covariance outlier; the second ensures a regular upper edge of the noise-only sample-covariance spectrum at every finite sample complexity.

```quote
(Bounded failure conditions.) In addition to (A1) and (A2), $\gamma_{+}<\infty$ and

$$\beta\,\mathbb{E}_{\gamma}\frac{1}{\gamma_{+}-\gamma}<1,\qquad\mathbb{E}_{\gamma}\frac{\gamma^{2}}{(\gamma_{+}-\gamma)^{2}}=\infty.$$
```

> [!notation]
> - $\gamma_+$ — the essential supremum of the noise variance law.
> - $\gamma$ — the random noise variance with law $P_\gamma$.
> - $\beta$ — the signal strength.

## Remarks

- This is the bounded-noise alternative to the unbounded variance support in [[Gaussian latent spike and coordinate noise in the heteroskedastic spiked model]]; either one makes unmasked linear reconstruction fail to recover the latent direction (Theorem 3.1 of [[medina2026hidden]]).
- The source states that the bounded variance law of its Figure 2(b) satisfies these conditions (Section 3 of [[medina2026hidden]]).
