---
type: paper
title: "One-Step Feature Learning in Two-Layer Networks: Polynomial Features"
authors: [Ethan Young, Guido Montúfar, Rishi Sonthalia]
year: 2026
venue: arXiv preprint
arxiv: "2612.15423"
summary: "After one weight-decayed gradient step on spiked Gaussian inputs, the feature matrix of a two-layer network gains a low-rank polynomial correction whose degree and rank one threshold exponent bounds."
review: draft
---

Let $n$ be the sample size, $d$ the input dimension and $m$ the width, growing together at fixed ratios, and let the inputs have covariance a possibly anisotropic, ill-conditioned bulk plus a rank-one spike of strength $n^{\nu}$, $0 \le \nu < 1/2$. The first layer takes one gradient step of size $\eta \asymp m^{\delta}$ with weight decay, under NTK or mean-field scaling.

> [!notation]
> - $q$ — the spike direction: the unit vector along which the input covariance carries the extra variance $n^{2\nu}$.
> - $\nu$ — the spike exponent: the spike adds $n^{2\nu}$ to the variance along $q$, with $0 \le \nu < 1/2$.
> - $\delta$ — the step-size exponent: the step size is $\eta \asymp m^{\delta}$.
> - $\gamma$ — the network normalization: the network scale is $\gamma_m = m^{-1/2}$ for NTK scaling and $m^{-1}$ for mean-field scaling.
> - $\kappa$ — the threshold exponent of the one-step feature hierarchy: it combines the network scaling, the step size and the spike strength; the source defines it from $\delta$ and the spike strength as $\kappa = \frac{1}{2} + \gamma_{\mathrm{sc}} - \delta - 2\nu$, with $\gamma_{\mathrm{sc}} = 0$ for NTK and $\gamma_{\mathrm{sc}} = 1/2$ for mean-field scaling.
> - $L_{\mathrm{tr}}$ — the degree of the generalized Hermite truncation of the activation, fixed as the sizes grow; the source writes it `L`.
> - $\mathrm{cut}_\kappa$ — the degree cutoff of the hierarchy: the smaller of $\lfloor (2\kappa)^{-1}\rfloor$ and the truncation degree $L_{\mathrm{tr}}$, at least $1$ when the hierarchy is non-empty; the source writes it `\ell_\kappa`, and the wiki writes $\ell$ for the loss.

- Proves that after the step, the feature matrix (with the activation replaced by a fixed-degree generalized Hermite truncation) equals a bulk reference term plus a low-rank polynomial correction of pure powers and mixed products of the input spike and the gradient directions, up to $o(\sqrt{n})$ operator-norm error, with every entry changed by at most $n^{-\kappa+o(1)}$; the correction keeps degrees up to $\ell_\kappa$ and has rank at most $\binom{\ell_\kappa + 3}{3}$ (Theorem 5).
- Proves that under a spectral gap the leading singular subspaces of the trained feature matrix align with those of the polynomial proxy (Corollary 6), and that the untrained feature matrix already carries pure powers of the input spike up to degree $\ell_\nu = \min\{L, \lfloor (1-2\nu)^{-1}\rfloor\}$ before training (Corollary 9).
- Shows that at the critical boundary $\kappa = 0$, in an isotropic-bulk mean-field example with labels aligned to the input spike, the preactivations change by an order-one amount along the spike, reaching the [[maximal update parametrization]] scale, while for any scaling with fixed $\kappa < 0$ the change diverges (Proposition 7).
- Constructs an example showing that the ordinary-power approximation of [[moniri2023theory]], which keeps only ordinary powers of the gradient direction, omits the variance shift coming from the bulk-gradient remainder and its normalized error diverges at the $\sqrt{n}$ scale, while the variance-matched proxy of the paper shrinks (Proposition 8, Figure 2).
- Shows that under power-law bulk spectral decay of $\Sigma_B$ the preactivation variances shrink with the dimension, which removes higher variance contractions from the hierarchy (Corollary 11) and, for sufficiently smooth activations, extends the $o(\sqrt{n})$ operator-norm approximation from the truncated activation to the full feature matrix (Corollary 12).
- Verifies the predictions numerically: the polynomial proxy on synthetic Gaussian data with a power-law bulk and a noisy single-index teacher, and the leading singular values of one update on MNIST and Fashion-MNIST and in deeper networks (Section 5, Figures 3 and 4).

## Limits

- The analysis is one gradient step on the first layer of a two-layer network in the proportional regime; the paper names as future work how these features influence subsequent steps, deeper networks and the test risk under ridge regression (Section 6).
- The $o(\sqrt{n})$ operator-norm approximation in Theorem 5 is for the fixed-degree Hermite truncation of the activation; it extends to the full activation only under power-law bulk spectral decay and smoothness of the activation (Corollary 12). For general non-decaying bulk spectra the extension is open.
- The bulk covariance needs only a bound on its operator norm, with no lower bound on its spectrum, but the residuals must satisfy a size bound (Assumption 3), and the Hermite coefficients must be uniformly bounded (Assumption 4, item (F)).