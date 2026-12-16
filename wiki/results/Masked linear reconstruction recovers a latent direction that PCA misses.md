---
type: result
summary: "In the heteroscedastic spiked model, linear dynamic masked reconstruction recovers the latent direction at linear sample complexity in every global minimizer; PCA alignment vanishes under unbounded support or bounded-noise conditions (A3)."
rigor: proved
kind: theorem
provenance: published
source: "[[medinamoreira2026hidden]]"
locator: "Theorem 3.1, Section 3; Assumption E.1"
assumes: ["[[Heteroscedastic spiked covariance data]]", "[[Gaussian latent priors and bounded positive variance support]]", "[[Tied single-unit autoencoder]]", "[[Linear activation of the single-unit autoencoder]]", "[[Masked reconstruction objective]]", "[[No explicit regularization]]", "[[Exact minimizer of the training objective]]", "[[Proportional growth of the sample and the input dimension]]"]
independent-of: [initialization]
shows: []
uses: ["[[Masking ratio]]"]
review: draft
---

Consider the [[Heteroscedastic spiked covariance data]] under [[Gaussian latent priors and bounded positive variance support]], a [[Tied single-unit autoencoder]] with [[Linear activation of the single-unit autoencoder|linear activation]] trained on the [[Masked reconstruction objective]] with [[No explicit regularization|no ridge penalty]] and with the objective averaged exactly over masks, at an [[Exact minimizer of the training objective|exact global minimizer]]. In the [[Proportional growth of the sample and the input dimension|proportional growth limit]] with load $\omega=n/d$, fixed signal strength $\beta>0$, and fixed expected masking ratio $\rho\in(0,1)$ ([[Masking ratio]]), there exist finite $A_{\mathrm{suff}}(a,\beta,\rho)$ and $\delta(a,\beta,\rho)>0$ such that for every fixed $\omega>A_{\mathrm{suff}}$, with probability tending to one the objective admits global minimizers and every global minimizer $\hat w$ has squared alignment

$$\tau_{u^\star}^2=\frac{\lvert\langle\hat w,u^\star\rangle\rvert^2}{\lVert\hat w\rVert_2^2\lVert u^\star\rVert_2^2}\geq\delta.$$

If, in addition, the variance support is unbounded or the bounded-noise conditions (A3) hold, then unmasked linear reconstruction (PCA) has $\tau_{u^\star}^2\to0$ in probability for every fixed $\omega>0$.

```quote
Under (A1) and (A2), there exist finite $A_{\rm suff}(a,\beta,\rho)$ and $\eta(a,\beta,\rho)>0$ such that, for every fixed $\alpha>A_{\rm suff}$, with probability tending to one the linear dynamic masking objective, with exact averaging over masks, admits global minimizers and every such minimizer satisfies $\theta_{\bm{u}^{\star}}^{2}\geq\eta$. If, additionally, the variance support is unbounded or the bounded-noise conditions (A3) hold, then unmasked linear reconstruction (PCA) has $\theta_{\bm{u}^{\star}}^{2}\to0$ in probability for every fixed $\alpha>0$.
```

> [!notation]
> - $\tau_{u^\star}$ — the cosine alignment between the learned weight vector and the shared latent direction $u^\star$.
> - $\hat w$ — a global minimizer of the masked reconstruction objective, a vector in $\mathbb{R}^d$.
> - $A_{\mathrm{suff}}(a,\beta,\rho)$ — the sufficient sample load above which the recovery guarantee holds.
> - $\delta(a,\beta,\rho)$ — a positive lower bound on the squared alignment.

## Proof

Proved in Appendix E of [[medinamoreira2026hidden]]. The proof shows that the population masked objective rewards off-diagonal covariance between visible and hidden coordinates and favors the shared direction over directions with sufficiently small overlap, then controls empirical fluctuations uniformly over candidate directions relative to the noise penalty, so the preference survives above a finite sample load for every global minimizer. The PCA failure follows from the PCA obstructions in Appendix E.1.2–E.1.3, and the unmasked linear autoencoder is equivalent to PCA via the leading empirical covariance direction.

## Remarks

- The guarantee is for linear activation, exact averaging over masks, and every global minimizer of the exact mask-averaged empirical objective; it gives a non-sharp sufficient sample load and does not locate the sharp recovery transition.
- Under homogeneous noise with Gaussian latent priors, PCA recovers above sample load $\omega=\beta^{-2}$, and the replica-symmetric prediction for linear dynamic masking gives the same threshold and asymptotic alignment.
- Because the source writes the sample load as `\alpha=n/d` and the noise variance as `\gamma_j^\star`, this note uses the wiki's $\omega$ and $\nu_j^\star$; the statement of Theorem 3.1 holds under the Gaussian prior and bounded positive-support specialisation recorded in Assumption E.1 of [[medinamoreira2026hidden]].
