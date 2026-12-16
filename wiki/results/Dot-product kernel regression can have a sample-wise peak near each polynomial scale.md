---
type: result
summary: Each spherical-harmonic degree in dot-product kernel regression contributes a variance peak at its polynomial sample scale, and the learning curve can be non-monotonic near each scale d^r/r!.
rigor: proved
kind: corollary
provenance: published
source: "[[xiao2022precise]]"
locator: "Section 4.1, Eq. (17), and Section 7"
assumes: ["[[Inputs uniform on the unit sphere in d dimensions]]", "[[Dot-product kernel with nonvanishing low-degree coefficients]]", "[[Target with deterministic low-degree harmonics and isotropic random high-degree harmonics]]", "[[Gaussian label noise]]", "[[Kernel ridge regression (definition)]]", "[[Exact minimizer of the training objective]]", "[[Polynomial sample scale at the spherical-harmonic degeneracy]]"]
independent-of: [initialization]
shows: ["[[Multiple descent of a risk curve]]"]
quantity: ["[[Population risk]]"]
models: ["[[Kernel ridge regression]]"]
about: ["[[Kernel regression learning curves]]"]
review: draft
---

Under the assumptions of [[The asymptotic test error of dot-product kernel regression at a polynomial scale has a bias-variance form]], with the target level $s = 1$ and fixed degree $r \ge 1$, let $\alpha = N_r/n$ and $\xi_r$ be as in [[The asymptotic test error of dot-product kernel regression at a polynomial scale has a bias-variance form|the asymptotic test-error theorem]]. The variance transform $\chi_{\mathrm{V}}(\alpha, \xi_r)$ of degree $r$ tends to zero as $\alpha \to 0$ and as $\alpha \to \infty$, is peaked at $\alpha = 1$, and its height at $\alpha = 1$ grows as $\xi_r^{1/2}$ when $\xi_r \to \infty$. In the sample-wise learning curve, the variance contribution of degree $r$ is evaluated at $\alpha = N_{\le r}/n$, so it is peaked near $n \approx N_{\le r} \sim d^r/r!$, and its peak height scales as $\xi_r^{1/2}$.

Consequently, the variance term of degree $r$ has a peak of height scaling as $\xi_r^{1/2}$ near $n \approx N_{\le r}$, and the source rigorously proves that the learning curve can be non-monotonic near $n \approx d^r/r!$ for each fixed degree $r \ge 1$; the multiple-descent curves shown in its figures have a peak near each scale. The peak is not forced: the source notes that when $\xi_r$ is small the heights of the peaks are small, and the multiple-descent phenomena can disappear so that the learning curve becomes monotone.

```quote
Recall that for each $r$, the variance term $\mathrm{V}_{r}$ could diverge to infinity as $\xi_{r}\to\infty$ at $\alpha=1$. Thus we might expect a peak in the learning curve for each $r$, yielding the multiple-descent phenomenon, as shown in Fig.1. However, such phenomena can disappear by making the heights of the peaks small via choosing $\xi_{r}$ small. [...] We rigorously prove that the learning curves can be non-monotonic near $m\propto d^{r}/r!$ for each $r\in{\mathbb{N}}^{*}$.
```

> [!notation]
> - $\chi_{\mathrm{V}}$ — the variance transform of the asymptotic test-error theorem.
> - $\xi_r$ — the effective regularization of degree $r$, $\xi_r = \hat h_r^2 / [\alpha(\lambda + \hat h_{>r}^2)]$.
> - $N_{\le r}$ — the number of spherical harmonics of degree at most $r$, $N_{\le r} = \sum_{j=1}^r N_j$.

## Proof

In the source, Section 4.1: the stated limits and peak of $\chi_{\mathrm{V}}$ follow from Eq. (17) with the closed form of $\chi_{\mathrm{V}}$ (Section C.5); the source bounds $\chi_{\mathrm{V}}$ below at $\alpha = 1$ by integrating the Marchenko–Pastur density over the shell where the argument of the transform lies between $\xi^{-1}/2$ and $\xi^{-1}$, which gives the order $\xi^{1/2}$, and the glued curve replaces $\alpha$ by $N_{\le r}/n$. The conclusion states that non-monotonicity near $d^r/r!$ is proved for each $r$.

## Remarks

- The source writes the sample size as `m`; this note writes $n$, and writes $N_{\le r}$ for the source's `N(d,\leq r)`.
- The peak is at $\alpha = 1$ for the single-degree variance, which corresponds to $n \approx N_r \sim d^r/r!$; in the glued curve the first argument of the variance is $N_{\le r}/n$, which is why the source places the $r$-th peak at $N_{\le r}$ in Appendix E.1.
- The height of the $r$-th variance term scales with $\xi_r^{1/2}$, where $\xi_r$ depends on the ratio of the degree-$r$ kernel coefficient to the coefficients above it and on the ridge penalty; the source's experiments report that increasing the ridge penalty reduces the number of peaks one by one and that a smaller spectral gap makes the curves monotone (Section 6 and Appendix E.2).
- The target level is taken to be $s = 1$ so that the isotropic random-coefficient condition covers every degree; the source's statement at a fixed $r$ uses the same condition above degree $r$.
