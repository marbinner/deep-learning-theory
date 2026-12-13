---
type: result
summary: "After one weight-decayed gradient step on spiked, anisotropic Gaussian inputs, the feature matrix of a two-layer network gains a low-rank polynomial correction whose degree and rank one threshold exponent bounds."
rigor: proved
kind: theorem
provenance: published
source: "[[young2026onestep]]"
locator: "Theorem 5"
assumes: ["[[Gaussian inputs with a rank-one spike over an anisotropic bulk]]", "[[Training residuals of controlled size]]", "[[One gradient step with weight decay on the first layer]]", "[[Proportional asymptotics]]"]
independent-of: [objective]
models: ["[[Two-layer network]]", "[[Spiked covariance model]]"]
review: draft
---

Let the inputs be [[Gaussian inputs with a rank-one spike over an anisotropic bulk]]: $n$ rows of covariance a bounded, possibly anisotropic and ill-conditioned bulk plus a rank-one spike of strength $n^{\nu}$, $0 \le \nu < 1/2$, in the [[Proportional asymptotics]] regime where the sample size $n$, the input dimension $d$ and the width $m$ grow together at fixed ratios. Let the first-layer weights be uniform on the unit sphere, the output weights independent Rademacher signs held fixed, and the network scale $\gamma_m = m^{-1/2-\gamma_{\mathrm{sc}}}$ with $\gamma_{\mathrm{sc}} \in \{0, 1/2\}$ for NTK and mean-field scaling. Let the training residuals satisfy [[Training residuals of controlled size]], and let the first layer take one [[One gradient step with weight decay on the first layer|weight-decayed gradient step]] $W_1 = \rho W_0 + \eta G$ with $\eta \asymp m^{\delta}$ and $|\rho| = O(1)$. Let the activation be continuously differentiable with a bounded, globally Lipschitz derivative and bounded Hermite coefficients up to a fixed truncation degree $L_{\mathrm{tr}}$. Define the threshold exponent

$$\kappa = \frac{1}{2} + \gamma_{\mathrm{sc}} - \delta - 2\nu$$

and the degree cutoff $\mathrm{cut}_\kappa = \min\{L_{\mathrm{tr}}, \lfloor (2\kappa)^{-1}\rfloor\}$. Suppose $\kappa > 0$, $|\rho| n^{\nu - 1/2} \log n \le n^{-\kappa + o(1)}$. Then, with probability $1 - o(1)$:

1. For $\kappa > 1/2$, the trained feature matrix with the activation replaced by its degree-$L_{\mathrm{tr}}$ generalized Hermite truncation differs from the bulk reference — the same truncation of the scaled initial weights on the bulk inputs alone — by $o(\sqrt{n})$ in operator norm.
2. For $1 \le \mathrm{cut}_\kappa \le L_{\mathrm{tr}}$, the polynomial proxy — the bulk reference plus a constant column across observations, accounting for the change in conditional means, plus a correction of pure powers and mixed Wick products of the input-spike term and the low-rank bulk gradient term up to total degree $\mathrm{cut}_\kappa$, with coefficients matched to each neuron's post-update preactivation variance — approximates the trained truncated feature matrix with $o(\sqrt{n})$ operator-norm error, and the correction has rank at most $\binom{\mathrm{cut}_\kappa + 3}{3}$.
3. The full and the truncated feature matrices differ entrywise from the bulk reference by at most $n^{-\kappa + o(1)} = o(1)$. The operator-norm conclusions 1 and 2 are for the truncated matrix; the entrywise bound is the one that also holds for the full feature matrix.

```quote
Suppose Assumptions 1–4 hold and $$\kappa>0,\quad 0\leq\nu<1/2,\quad|\rho|=O(1),\quad|\rho|n^{\nu-1/2}\log n\leq n^{-\kappa+o(1)}.$$ With probability $1-o(1)$, the following conclusions hold. [...] For $1\leq\ell_{\kappa}\leq L$, the proxy $\widehat{F}_{1}^{(L,\tau)}=F_{B}^{(L,\tau)}+\mathcal{P}_{\ell_{\kappa}}(P_{S},P_{B})$ satisfies $$\|F_{1}^{(L,\tau)}-\widehat{F}_{1}^{(L,\tau)}\|_{\mathrm{op}}=o(\sqrt{n}),\qquad\rank\mathcal{P}_{\ell_{\kappa}}\leq\binom{\ell_{\kappa}+3}{3}.$$ [...] The full and truncated maps additionally satisfy $$\|F_{1}-F_{B}\|_{\max},\quad\|F_{1}^{(L,\tau)}-F_{B}^{(L,\tau)}\|_{\max}\leq n^{-\kappa+o(1)}=o(1).$$
```

> [!notation]
> - $\gamma_{\mathrm{sc}}$ — the scaling index of the network scale: $\gamma_m = m^{-1/2-\gamma_{\mathrm{sc}}}$, so $\gamma_{\mathrm{sc}} = 0$ is NTK scaling and $\gamma_{\mathrm{sc}} = 1/2$ is mean-field scaling.
> - $\delta$ — the step-size exponent: the step size is $\eta \asymp m^{\delta}$.
> - $\nu$ — the spike exponent: the spike adds $n^{2\nu}$ to the variance along $q$, with $0 \le \nu < 1/2$.
> - $\kappa$ — the threshold exponent: it combines the network scaling, the step size and the spike strength, and sets the degree cutoff of the hierarchy.
> - $L_{\mathrm{tr}}$ — the truncation degree of the generalized Hermite expansion of the activation, fixed as the sizes grow; the source writes it `L`.
> - $\mathrm{cut}_\kappa$ — the degree cutoff: the smaller of $\lfloor (2\kappa)^{-1}\rfloor$ and $L_{\mathrm{tr}}$, at least $1$ when the hierarchy is non-empty; the source writes it `\ell_\kappa`, and the wiki writes $\ell$ for the loss.
> - $\rho$ — the shrinkage factor of the weight decay, $\rho = 1 - \eta\lambda$ with $|\rho| = O(1)$.
> - $F_{\mathrm{tr}}$ — the trained feature matrix with the activation replaced entrywise by its degree-$L_{\mathrm{tr}}$ generalized Hermite truncation at each row's initial preactivation variance; the source writes it `F_1^{(L,τ)}`.
> - $F_{\mathrm{B}}^{\mathrm{tr}}$ — the bulk reference with the same truncation: the scaled initial weights on the bulk inputs alone; the source writes it `F_B^{(L,τ)}`.
> - $F_{\mathrm{spike}}$ — the input-spike preactivation term: the rank-at-most-one part of the preactivations along the spike direction, from both the initial weights and the update; the source writes it `P_S`.
> - $F_{\mathrm{bulk}}$ — the low-rank bulk update: the part of the gradient of rank at most two, evaluated on the bulk inputs; the source writes it `P_B`.

## Proof

In the source, Appendix C.1: an exact Wick expansion of the trained features around the bulk reference, operator-norm bounds on the Wick remainder by hypercontractivity and a spectral-norm bound, degree truncation and a rank bound by a hockey-stick identity, and an entrywise bound by the mean value theorem and the Lipschitz continuity of the activation.

## Remarks

- The bulk covariance needs only a bound on its operator norm: it may be anisotropic, ill-conditioned or singular, and no lower bound on its spectrum is needed. The loss and the labels enter only through [[Training residuals of controlled size]]: no target model, single-index or otherwise, is assumed, and the activation need not be centered.
- The result covers both scalings and allows weight decay with $|\rho| = O(1)$. The scale condition $|\rho| n^{\nu-1/2}\log n \le n^{-\kappa+o(1)}$ keeps the initial spike term no larger than the gradient-update scale; with a nonzero input spike and $|\rho|$ a nonzero constant it requires $\kappa \le 1/2 - \nu$, so the negligible-update regime $\kappa > 1/2$ then needs weight decay to make $|\rho|$ small enough. Without a spike the condition is not needed.
- The operator-norm bounds are for the fixed-degree Hermite truncation of the activation. The entrywise bound holds for the full feature matrix as well; the operator-norm approximation extends to the full activation under power-law bulk spectral decay and smoothness of the activation, which is a separate corollary of the source.
- [[moniri2023theory]] state the same kind of expansion for isotropic, unspiked inputs, mean-field scaling, $\rho = 1$ and Gaussian outer weights, with the spikes as ordinary powers of the estimated target direction and exact limits for the training and test errors of a ridge readout; their step-size windows correspond to this theorem's degree cutoffs. The source shows that their ordinary-power formula omits the variance contractions of the bulk-gradient remainder and that the omission makes its error diverge; this theorem's correction keeps the constant variance-shift term that the ordinary-power form drops.
- The source writes the truncation degree as `L`, the degree cutoff as `ℓ_κ`, the bulk covariance as `Σ_B` and the spike direction as `q`; this wiki writes $L_{\mathrm{tr}}$, $\mathrm{cut}_\kappa$, $\Sigma_\mathrm{B}$ and quotes `q` as code.