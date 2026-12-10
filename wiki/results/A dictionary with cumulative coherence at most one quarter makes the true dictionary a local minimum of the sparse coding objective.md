---
type: result
summary: "For a reference dictionary of cumulative coherence at most 1/4 with small sparsity, penalty and noise, the expected objective has a local minimum within a radius set by the noise, without outliers and as the signals tend to infinity."
rigor: proved
kind: theorem
provenance: published
source: "[[gribonval2015sparse]]"
locator: "Theorem 1, Section III-A"
assumes: ["[[Sparse signals from a reference dictionary]]", "[[Bounded sparse signal model]]", "[[Incoherent reference dictionary]]"]
independent-of: ["architecture", "initialization"]
models: []
architectures: []
review: draft
---

Consider the [[Sparse dictionary learning (objective)|sparse dictionary learning objective]] $F_{\mathbf{X}}$ with the $\ell_1$ penalty $g(\boldsymbol{\alpha}) = \lambda \lVert \boldsymbol{\alpha} \rVert_1$, over dictionaries with unit-norm atoms, and signals drawn under the [[Sparse signals from a reference dictionary]] and [[Bounded sparse signal model]] assumptions from a reference dictionary $\mathbf{D}^{o}$. If

- the **cumulative coherence** of the reference dictionary is bounded, $\mu_k(\mathbf{D}^{o}) \le 1/4$, and the sparsity is small enough, $k \le p / \big(16(\lVert \mathbf{D}^{o} \rVert_2 + 1)^2\big)$, the spectral norm of $\mathbf{D}^{o}$;
- the coefficient distribution satisfies $\frac{\mathbb{E}\,\alpha^2}{\alpha_{\max} \, \mathbb{E}\,|\alpha|} > 84 (\lVert \mathbf{D}^{o} \rVert_2 + 1) \frac{(k/p) \lVert [\mathbf{D}^{o}]^{\top}\mathbf{D}^{o} - \mathbf{I} \rVert_{\mathrm{F}}}{1 - 2\mu_k(\mathbf{D}^{o})}$;
- the penalty is small, $\lambda \le \underline{\alpha}/4$, and the noise bounded relative to the coefficients, $\varepsilon_{\max} / \alpha_{\max} < \tfrac{7}{2}(C_{\max} - C_{\min})\,\bar{\lambda}$,

where the almost-sure bounds $\alpha_{\max}$ and $\varepsilon_{\max}$ on the norms of the coefficient vector and of the noise, $\underline{\alpha}$ the smallest non-zero coefficient magnitude, $\bar{\lambda} = \lambda / \mathbb{E}|\alpha|$, and $C_{\min}, C_{\max}$ are explicit constants of the model parameters, then the expected objective $\mathbf{D} \mapsto \mathbb{E}\, F_{\mathbf{X}}(\mathbf{D})$ has a local minimum $\hat{\mathbf{D}}$ with

$$\lVert \hat{\mathbf{D}} - \mathbf{D}^{o} \rVert_{\mathrm{F}} < r$$

for every resolution $r$ with $C_{\min}\,\bar{\lambda} < r < C_{\max}\,\bar{\lambda}$ and the noise small enough relative to the radius, $\varepsilon_{\max} / \alpha_{\max} < \tfrac{7}{2}(C_{\max}\,\bar{\lambda} - r)$. The source proves the finite-sample version, with an explicit number of training samples, and robustness to outliers, as a separate theorem.

```quote
Consider the following assumptions: [...] Coherence and sparsity level: consider $\mathbf{D}^{o}\in\mathcal{D}$ and $k$ such that [...] Then, for any resolution $r>0$ such that [...] the function $\mathbf{D}\in\mathcal{D}\mapsto{\mathbb{E}}\ F_{\mathbf{X}}(\mathbf{D})$ admits a local minimum $\hat{\mathbf{D}}$ such that $\|\hat{\mathbf{D}}-\mathbf{D}^{o}\|_{F}<r$.
```

> [!notation]
> - $\mu_k(\mathbf{D}^{o})$ — the cumulative coherence of order $k$ of a dictionary.
> - $\bar{\lambda}$ — the reduced regularization parameter, $\lambda / \mathbb{E}|\alpha|$.
> - $C_{\min}$ and $C_{\max}$ — the explicit lower and upper constants of the model parameters that bound the resolution $r$ from below and above.
> - $r$ — the resolution: the Frobenius radius of the ball around $\mathbf{D}^{o}$ that contains the local minimum.
> - $\hat{\mathbf{D}}$ — the local minimum the theorem produces.
> - $\alpha_{\max}$ — the almost-sure upper bound on the norm of the coefficient vector.
> - $\varepsilon_{\max}$ — the almost-sure upper bound on the norm of the noise.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

## Proof

In the source, Sections III-A and IV. The proof writes the difference of the objective at a dictionary and at $\mathbf{D}^{o}$ as an expectation over the signal model, expands it under the fixed-support objective $\psi_{\mathbf{x}}$ (Proposition 1), bounds it below on spheres around $\mathbf{D}^{o}$ by a quadratic in the radius (Proposition 2), and shows that within a small radius the exact-recovery arguments of bounded-model sparse recovery (Proposition 3) make the true objective and its fixed-support idealization coincide, so the bound transfers to $F_{\mathbf{X}}$.

## Remarks

- The theorem says a local minimum exists near $\mathbf{D}^{o}$; it says nothing about finding it, and it does not exclude other local minima farther away. See [[Local identifiability]].
- The bound on the cumulative coherence restricts the sparsity level more than the weaker restricted isometry property would; the source leaves the extension to the restricted isometry property open.
- The coefficient condition confines the overcompleteness to $p \lesssim m^2$; the source notes this is likely an artifact of the coherence-based proof.
- The radius $r$ scales with $\bar{\lambda}$, so with noise the resolution is limited from below by a quantity proportional to the relative noise level; for an orthonormal dictionary and no noise the source's finite-sample theorem reaches any resolution with $n = \Omega(mp^3 + xp^2)$ samples at confidence level $x$, a number independent of the resolution.