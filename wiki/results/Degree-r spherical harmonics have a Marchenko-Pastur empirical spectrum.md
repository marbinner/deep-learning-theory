---
type: result
summary: For uniform inputs on the unit sphere, the empirical spectrum of the degree-r spherical-harmonic feature matrix converges to the Marchenko-Pastur law when its number of harmonics over n tends to a fixed constant.
rigor: proved
kind: theorem
provenance: published
source: "[[xiao2022precise]]"
locator: "Theorem 1"
assumes: ["[[Inputs uniform on the unit sphere in d dimensions]]", "[[Polynomial sample scale at the spherical-harmonic degeneracy]]"]
independent-of: [target, architecture, initialization, objective, algorithm]
about: ["[[Kernel regression learning curves]]"]
review: draft
---

Let the training inputs $x_1, \dots, x_n$ be independent draws from the uniform distribution on the unit sphere $\mathbb{S}^{d-1}$ in $\mathbb{R}^d$ ([[Inputs uniform on the unit sphere in d dimensions]]), and fix an integer $r \ge 1$ and $\alpha \in (0, \infty)$ with $N_r/n \to \alpha$ as $d \to \infty$ ([[Polynomial sample scale at the spherical-harmonic degeneracy]]). Let $Y_r(X)$ be the $n \times N_r$ matrix whose $i$-th row is the vector $Y_r(x_i)$ of degree-$r$ spherical harmonics evaluated at $x_i$. Then, as $d \to \infty$, the empirical spectral distribution of

$$\frac{1}{n} Y_r(X)^\top Y_r(X)$$

converges in distribution to the Marchenko–Pastur law of aspect ratio $\alpha$.

```quote
#### Theorem 1 .

For fixed $r\in{\mathbb{N}}$ and $\alpha\in(0,\infty)$, if $N(d,r)/m\to\alpha\in(0,\infty)$ as $d\to\infty$, then the empirical spectral distribution of $\frac{1}{m}Y_{r}({\bm{X}})^{\top}Y_{r}({\bm{X}})$ converges in distribution to the Marchenko-Pastur distribution $\mu_{\mathrm{M}P(\alpha)}$ .
```

> [!notation]
> - $Y_r(X)$ — the $n \times N_r$ matrix whose $i$-th row is the vector $Y_r(x_i)$ of degree-$r$ spherical harmonics at the training input $x_i$; $Y_r(x)$ is that vector at a fresh input $x$.

## Proof

In the source, Section 3 with Appendix B: the convergence is read from the Stieltjes transform of the empirical spectral measure; the criterion of Bai and Zhou reduces it to concentration of quadratic forms of degree-$r$ spherical harmonics, which follows from hypercontractivity and the asymptotic decorrelation of distinct harmonics (Eqs. (6)–(9)).

## Remarks

- Theorem 1 is about the feature matrix of spherical harmonics alone; it assumes no kernel coefficients, no target and no estimator, and it is the technical input to the test-error formula of [[The asymptotic test error of dot-product kernel regression at a polynomial scale has a bias-variance form]].
- The source writes the sample size as `m`, the number of degree-$r$ harmonics as `N(d,r)` and the aspect ratio as $\alpha$; this note writes $n$, $N_r$ and keeps $\alpha$, since $m$ is the width in this wiki's notation.
- The same law was known for $r=1$, where the degree-one spherical-harmonic feature matrix is the input matrix up to a normalizing constant, so the result is the standard Marchenko–Pastur law for an isotropic sample covariance ([[xiao2022precise]], Section 3).
