---
type: result
summary: "In a weak-signal replica expansion, the weak recovery threshold load tends to the noise-variance scale kappa-two over beta-squared; its leading excess falls as 1/k and is smallest at masking ratio one half."
rigor: heuristic
provenance: published
source: "[[medinamoreira2026hidden]]"
locator: "Section 4, Eq. (7); Appendix D.2.1"
assumes: ["[[Heteroscedastic spiked covariance data]]", "[[Tied single-unit autoencoder]]", "[[Activation vanishing at zero with nonzero slope]]", "[[Masked reconstruction objective]]", "[[No explicit regularization]]", "[[Weak-signal asymptotics of masked reconstruction]]"]
independent-of: [initialization, algorithm]
shows: []
uses: ["[[Masking ratio]]"]
review: draft
---

Consider the [[Heteroscedastic spiked covariance data]] with a [[Tied single-unit autoencoder]] whose activation satisfies [[Activation vanishing at zero with nonzero slope]], a fixed masking ratio $\rho\in(0,1)$ ([[Masking ratio]]) and $k$ masks per sample, trained on the [[Masked reconstruction objective]] with [[No explicit regularization|no ridge penalty]], in the [[Weak-signal asymptotics of masked reconstruction]]. The replica prediction for the weak recovery threshold load $\omega_{\mathrm{sm}}^{(k)}$ is

$$\omega_{\mathrm{sm}}^{(k)}=\frac{\kappa_2}{\beta^2}\left[1+\frac{1}{k}\left(\frac{1}{2\rho(1-\rho)}-1\right)\right]\left[1+o_\beta(1)\right],$$

where $\kappa_2$ is the second moment of the coordinate variance and $\omega=n/d$. Thus the threshold decreases with the number $k$ of masks per sample: doubling $k$ halves the leading excess over $\kappa_2/\beta^2$, and at fixed $k$ the excess coefficient is smallest at $\rho=1/2$. The dynamic-masking limit is obtained by taking $k\to\infty$ after the weak-signal limit.

```quote
The replica equations describe learning at finite signal strength $\beta$. A weak-signal expansion ($\beta\ll 1$) isolates a simple expression for the sample complexity as a function of the number of masks. For activations satisfying $\sigma(0)=0$ and $\sigma(x)=s_{\sigma}x+O(x^{2})$ as $x\to 0$, with $0<s_{\sigma}<\infty$, fixed $\rho$, $\lambda_{R}=0$, we have that the weak recovery threshold follows [...] The derivation and conditions underlying this expansion are given in Secs. D.2 and D.2.1. The prefactor $\kappa_{2}/\beta^{2}$ sets the weak-signal scale, including the cost of variance heterogeneity. At leading order, mask diversity lowers the excess threshold by a term proportional to $1/K$: doubling $K$ halves this excess sample requirement, with smaller absolute gains at each doubling.
```

> [!notation]
> - $\omega_{\mathrm{sm}}^{(k)}$ — the replica-predicted weak recovery threshold sample load $n/d$ for $k$ masks per sample; the source writes it `\alpha_{c,\mathrm{sm}}^{(K)}`.

## Derivation

Derived in Appendix D.2 of [[medinamoreira2026hidden]] by a replica calculation: the high-dimensional saddle-point equations for feature recovery are expanded in the weak-signal limit $\beta\downarrow0$ with $\lambda=0$, fixed masking ratio $\rho\in(0,1)$ and fixed $k$, giving Eq. (7). The paper compares the predicted learning curves and threshold ordering with finite-dimensional numerical training across linear, ReLU, ELU and tanh activations in Figure 3.

## Remarks

- The leading law is shared by linear, tanh and ELU activations; ReLU has a different coefficient but retains the same ordering in $k$.
- Beyond the weak-signal limit, the source reports that threshold ratios computed from the full replica equations continue to decrease with $k$, and that dynamic masking can additionally favour coordinates with lower nuisance variance near the recovery transition while static masking reflects noise heterogeneity only through $\kappa_2$.
- The formula is a replica prediction, not a proved finite-sample theorem; the paper's rigorous recovery statement is [[Masked linear reconstruction recovers a latent direction that PCA misses]].
