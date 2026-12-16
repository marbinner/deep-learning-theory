---
type: assumption
summary: "The latent coefficients and spike coordinates are standard normal and the mean-one coordinate variance law is supported away from zero and has finite second moment."
axis: data
source: "[[medinamoreira2026hidden]]"
locator: "Section 3, Assumption E.1 (A1)–(A2)"
review: draft
---

The latent coefficients of the heteroscedastic spiked covariance data and each coordinate of the shared latent direction are independent standard normal random variables, and the coordinate variance law is fixed as the dimension grows: it has mean one, is supported in $[a,\infty)$ for some $a>0$, and has finite second moment.

```quote
We specialize the model of Sec. 2 to $P_{u}=P_{\lambda}=\mathcal{N}(0,1)$ and a fixed, mean-one variance law supported in $[a,\infty)$ for some $a>0$, with finite second moment.
```

> [!notation]
> - $a$ — a positive lower bound on the support of the coordinate variance law.

## Remarks

- This is the specialization used for the proved separation between masked linear reconstruction and PCA in [[medinamoreira2026hidden]], Theorem 3.1.
- The finite-$K$ and weak-signal statements use the general model of [[Heteroscedastic spiked covariance data]] without requiring this bounded positive support.
