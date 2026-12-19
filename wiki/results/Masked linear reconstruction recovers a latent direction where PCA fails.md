---
type: result
kind: theorem
summary: "In a heteroskedastic spiked model, minimizers of the linear dynamic masked objective align with the latent direction above a sufficient sample complexity, while PCA fails if noise support is unbounded or bounded-noise conditions hold."
rigor: proved
provenance: published
source: "[[medina2026hidden]]"
locator: "Theorem 3.1"
assumes: ["[[Heteroskedastic spiked covariance model]]", "[[Gaussian latent spike and coordinate noise in the heteroskedastic spiked model]]", "[[Tied single-unit autoencoder]]", "[[Linear activation of the single-unit autoencoder]]", "[[Linear masked autoencoder with no ridge penalty]]", "[[Proportional growth of the sample and the input dimension]]", "[[Unbounded variance support or bounded-noise PCA failure]]"]
independent-of: [target, initialization, algorithm]
about: ["[[Masked prediction theory]]", "[[Masking rate and latent structure]]"]
review: draft
---

Assume the data follow the [[Heteroskedastic spiked covariance model]] with the Gaussian latent and spike distributions and the mean-one variance law of [[Gaussian latent spike and coordinate noise in the heteroskedastic spiked model]], and let the masked linear autoencoder be trained with the objective of [[Linear masked autoencoder with no ridge penalty]] in the proportional limit of [[Proportional growth of the sample and the input dimension]]. Write $\chi = n/d$ for the sample complexity. Then there exist finite constants $A_{\mathrm{suff}}(a,\beta,\rho)$ and $c_{\mathrm{align}}(a,\beta,\rho) > 0$ such that, for every fixed $\chi > A_{\mathrm{suff}}$, with probability tending to one the dynamic masked objective admits global minimizers and every global minimizer $\hat w$ satisfies

$$\frac{\left|\langle \hat w, u^\star \rangle\right|^2}{\lVert \hat w \rVert^2\,\lVert u^\star \rVert^2} \ge c_{\mathrm{align}} .$$

If in addition [[Unbounded variance support or bounded-noise PCA failure]] holds, then unmasked linear reconstruction (equivalently PCA) has squared alignment with $u^\star$ tending to zero in probability for every fixed $\chi > 0$. The source writes the squared alignment as `$θ_{u^*}^2$` and the alignment lower bound as `$η$`; its sample complexity is $\chi$.

```quote
#### Theorem 3.1 (Recovery by masked reconstruction and separation from PCA) .

Under (A1) and (A2), there exist finite $A_{\rm suff}(a,\beta,\rho)$ and $\eta(a,\beta,\rho)>0$ such that, for every fixed $\alpha>A_{\rm suff}$, with probability tending to one the linear dynamic masking objective, with exact averaging over masks, admits global minimizers and every such minimizer satisfies $\theta_{\bm{u}^{\star}}^{2}\geq\eta$. If, additionally, the variance support is unbounded or the bounded-noise conditions (A3) hold, then unmasked linear reconstruction (PCA) has $\theta_{\bm{u}^{\star}}^{2}\to 0$ in probability for every fixed $\alpha>0$.
```

> [!notation]
> - $\chi$ — the sample complexity $n/d$, fixed as $n,d\to\infty$; the source writes `\alpha`.
> - $A_{\mathrm{suff}}$ — the sufficient sample complexity threshold, a finite constant depending on $a,\beta,\rho$.
> - $c_{\mathrm{align}}$ — a positive lower bound on the squared alignment of the minimizer with the spike; the source writes `\eta`.
> - $a$ — the positive lower bound of the support of the coordinate variance law.
> - $\beta$ — the signal strength.
> - $\rho$ — the masking ratio.
> - $\hat w$ — a global minimizer of the linear masked objective.
> - $u^\star$ — the planted latent direction (spike).

## Proof

The source proves the recovery and separation in Appendix E of [[medina2026hidden]]. It first shows that the population masked objective favors an informative direction over all directions with sufficiently small overlap with the spike, then controls empirical fluctuations uniformly over candidate directions relative to the noise penalty, so that the preference survives for sufficiently large finite sample complexity. The argument applies to every global minimizer of the objective. The PCA obstruction uses the equivalence between unmasked linear reconstruction and PCA and the bounded-noise or unbounded-support arguments of Section E.1 of the source.

## Remarks

- The two halves of the theorem compare objectives on the same dataset: the masked predictor recovers the spike with $n = O(d)$ samples, while PCA does not align with it for any fixed $\chi > 0$ under the heterogeneous-noise conditions.
- The sample complexity bound $A_{\mathrm{suff}}$ is deliberately non-sharp; the source notes that replica calculations, which are heuristic, locate sharper weak-recovery thresholds (Section 4 of [[medina2026hidden]]).
- The theorem concerns every global minimizer of the exact mask-averaged (dynamic masking) objective and makes no claim about convergence of a particular training algorithm.
- On [[Masking rate and latent structure]]: this note's own reading of where the theorem stands on the open problem, and not a claim of [[medina2026hidden]], which frames its result against the question of why masked prediction learns representations that unmasked reconstruction misses (Section 1). What the theorem proves is that on the same dataset every global minimizer $\hat w$ of the exact mask-averaged objective has squared alignment at least $c_{\mathrm{align}}$ with $u^\star$ once $\chi > A_{\mathrm{suff}}$, while PCA's alignment tends to zero for every fixed $\chi > 0$ under unbounded variance support or the bounded-noise conditions, so that the same dataset contains a recoverable feature that its leading principal component misses. On the open problem this is one setting in which a masked predictor is shown to align with the latent direction $u^\star$ where unmasked reconstruction does not. The separation holds at every masking ratio: $\rho\in(0,1)$ is held fixed as $n,d\to\infty$ and only the constants depend on it, so the theorem locates no transition in $\rho$. What it does not locate is the sharp threshold in $\chi$: the bound $A_{\mathrm{suff}}$ is deliberately non-sharp, and the source says so (Section 3), leaving that threshold to the replica analysis of Section 4.
