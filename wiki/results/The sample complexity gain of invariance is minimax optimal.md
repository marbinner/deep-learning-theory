---
type: result
summary: "The excess risk of kernel ridge regression on an invariant target is at least the minimax lower bound of the invariant class, so the sample-complexity gain of the symmetry cannot be improved under the same assumptions."
rigor: proved
kind: theorem
provenance: published
source: "[[tahmasebi2023exact]]"
locator: "Theorem 4.3"
assumes: ["[[Group-invariant target]]", "[[Inputs uniform on a compact manifold]]", "[[Conditional noise bound on the label]]"]
independent-of: [initialization]
about: ["[[Sample complexity of invariance]]"]
models: ["[[Kernel ridge regression]]"]
review: draft
---

For every estimator $\hat f$ of a target $f^\star$ in the unit ball of the invariant Sobolev space $\mathcal{H}^{s}_{\mathrm{inv}}(\mathcal{M})$ — with $\mathcal{M}$, $G$, the isometric action and the noise as in [[Invariance multiplies the effective sample size of kernel ridge regression]] — the worst-case excess risk satisfies

$$\sup_{\substack{f^\star \in \mathcal{H}^{s}_{\mathrm{inv}}(\mathcal{M}) \\ \lVert f^\star \rVert_{\mathcal{H}^{s}_{\mathrm{inv}}(\mathcal{M})} = 1}} \mathbb{E}\bigl[\mathcal{R}(\hat f) - \mathcal{R}(f^\star)\bigr] \geq C_\kappa \Bigl(\frac{\omega_d}{(2\pi)^d}\frac{\sigma^2\,\mathrm{vol}(\mathcal{M}/G)}{n}\Bigr)^{s/(s+d/2)},$$

with $C_\kappa$ a constant depending only on $\kappa$. This matches the upper bound of [[Invariance multiplies the effective sample size of kernel ridge regression]] up to the constant, and shows that the prefactor $\frac{\omega_d}{(2\pi)^d}\mathrm{vol}(\mathcal{M}/G)$ in the effective sample size is the right one in the dimension $d$.

```quote
Theorem 4.3 (Minimax optimality) . For any estimator $\hat{f}$, [...] $\displaystyle\sup_{\begin{subarray}{c}f^{\star}\in\mathcal{H}^{s}_{\inv}(\mathcal{M})\\ \|f^{\star}\|_{\mathcal{H}^{s}_{\inv}(\mathcal{M})}=1\end{subarray}}\mathbb{E}\Big[\mathcal{R}(\hat{f})-\mathcal{R}(f^{\star})\Big]\geq C_{\kappa}\Big(\frac{\omega_{d}}{(2\pi)^{d}}\frac{\sigma^{2}\vol(\mathcal{M}/G)}{n}\Big)^{s/(s+d/2)},$ [...] where $C_{\kappa}$ is a constant only depending on $\kappa$, and $\omega_{d}$ is the volume of the unit ball in $\mathbb{R}^{d}$. [...] Note that the above minimax lower bound not only proves that the achieved bound by the KRR estimator is optimal, but also shows the optimality of the prefactor characterized in Theorem 4.1 with respect to the effective dimension $d$ (up to multiplicative constants depending on $\kappa$).
```

> [!notation]
> - $\mathcal{M}$ — the input manifold of the setting of [[Invariance multiplies the effective sample size of kernel ridge regression]].
> - $G$ — the compact Lie group acting on $\mathcal{M}$.
> - $\mathcal{H}^{s}_{\mathrm{inv}}(\mathcal{M})$ — the invariant Sobolev space: $G$-invariant functions on $\mathcal{M}$ with square-integrable derivatives up to order $s$.
> - $C_\kappa$ — the constant of the lower bound, depending only on $\kappa$.
> - $\omega_d$ — the volume of the unit ball in $\mathbb{R}^d$.
> - $\mathrm{vol}$ — the volume of a set on the manifold, as of the quotient space.
> - $\mathcal{R}$ — the population risk, the expected squared error.
> - $s$ — the smoothness of the invariant Sobolev space of the kernel.
> - $\vartheta$ — the smoothness exponent of the target relative to the kernel.
> - $\hat f$ — the kernel ridge regression estimator of the source.

## Remarks

- The lower bound is stated for $\vartheta = 1$, that is, a target in $\mathcal{H}^{s}_{\mathrm{inv}}(\mathcal{M})$ itself rather than in the smoother-indexed space $\mathcal{H}^{s\vartheta}_{\mathrm{inv}}(\mathcal{M})$; the source says so before the theorem ("For simplicity, we assume $\theta=1$").
- The supremum is over the unit ball of the invariant Sobolev space: the class of targets is the one the estimator is allowed to learn from, and no estimator can do better on all of them at once.
- The constant $C_\kappa$ is explicit in the appendix of the source but depends on $\kappa$, the constant that sets the kernel smoothness; the optimality claim is up to such constants.
- [[bietti2021sample]] shows in its Appendix B.6 that the gain by the factor $|G|$ on the sphere is asymptotically minimax optimal over the invariant targets of its assumption (A2), for the kernel constructed there.