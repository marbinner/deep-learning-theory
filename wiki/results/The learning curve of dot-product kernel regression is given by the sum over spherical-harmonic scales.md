---
type: result
summary: Under the polynomial sample scaling with target level equal to the scaling degree, the test error of dot-product kernel regression equals a closed-form learning curve summing bias and variance over all harmonic degrees.
rigor: proved
kind: corollary
provenance: published
source: "[[xiao2022precise]]"
locator: "Corollary 1 and Eq. (20)"
assumes: ["[[Inputs uniform on the unit sphere in d dimensions]]", "[[Dot-product kernel with nonvanishing low-degree coefficients]]", "[[Target with deterministic low-degree harmonics and isotropic random high-degree harmonics]]", "[[Gaussian label noise]]", "[[Kernel ridge regression (definition)]]", "[[Exact minimizer of the training objective]]", "[[Polynomial sample scale at the spherical-harmonic degeneracy]]"]
independent-of: [initialization]
quantity: ["[[Population risk]]"]
models: ["[[Kernel ridge regression]]"]
about: ["[[Kernel regression learning curves]]"]
review: draft
---

Let the inputs, kernel, target, label noise and fit satisfy the assumptions of [[The asymptotic test error of dot-product kernel regression at a polynomial scale has a bias-variance form]] at a fixed degree $r \ge 1$, with the target level $s$ equal to $r$ and $N_r/n \to \alpha \in (0, \infty)$. For each integer $k \ge 1$, let $\mathcal{B}_k$ and $\mathcal{V}_k$ be the bias and variance functions of [[The asymptotic test error of dot-product kernel regression at a polynomial scale has a bias-variance form|the asymptotic test-error formula]] with $r$ replaced by $k$; write $N_{\le k} = \sum_{j=1}^{k} N_j$. Define the sample-wise learning curve

$$\mathrm{LC}(n) = \sum_{k=1}^{\infty} \left[ \mathcal{B}_k\left(\frac{N_k}{n}\right) - (k-1) F_k^2 + \mathcal{V}_k\left(\frac{N_{\le k}}{n}\right) \right].$$

Then, conditional on the training inputs, the average squared test error over the random target coefficients, the label noise and a fresh input satisfies

$$\mathrm{Err} = \mathrm{LC}(n) + \Delta_d,$$

where $\Delta_d \to 0$ in probability as $d \to \infty$.

```quote
#### Corollary 1 .

If, for $1\leq r\in{\mathbb{N}}$, (1) $N(d,r)/m\to\alpha$ for some $\alpha\in(0,\infty)$, or (2) $d^{r-1+\delta}\lesssim m\lesssim d^{r-\delta}$ for some $\delta\in(0,1/2)$, then

$\displaystyle \mathrm{Err}({\bm{X}};{\bm{f}},\hat{\bm{h}},\lambda)=\mathrm{LC}(m;\lambda,{\bm{f}},\hat{\bm{h}})+\Delta_{d}$

(21)

where $\Delta_{d}\to 0$ in probability as $d\to\infty$.
```

> [!notation]
> - $\mathrm{LC}(n)$ — the closed-form sample-wise learning curve above.
> - $N_{\le k}$ — the number of spherical harmonics of degree at most $k$, $N_{\le k} = \sum_{j=1}^k N_j$.

## Proof

In the source, Section 4.1: the noncritical limits $\alpha \to \infty$ and $\alpha \to 0^+$ of Theorem 2 show that the regressor learns all modes below a degree and none above it, so the single-degree formulas can be glued across degrees; subtracting $(k-1)F_k^2$ in the bias removes the target power counted by lower-degree bias terms. The finite-size improvement replaces $\alpha$ in the variance by $N_{\le k}/n$.

## Remarks

- The source writes the sample size as `m` and the summation index as `r`; this note writes $n$ and sums over the degree index $k$, reserving $r$ for the fixed scaling degree. The source's `N(d,\le r)` is written $N_{\le k}$.
- This statement covers the critical case (1) of the source's Corollary 1, which is the case furnished by [[Polynomial sample scale at the spherical-harmonic degeneracy]]; the source also states the noncritical range (2).
- The source notes that using $N_{\le k}$ in the variance rather than $N_k$ captures the finite-size correction more accurately (Section 4.1 and Appendix E.1).
- The curve is the sum of one bias and one variance term per degree, and the variance terms are the source of the multiple sample-wise peaks; see [[Dot-product kernel regression can have a sample-wise peak near each polynomial scale]].
