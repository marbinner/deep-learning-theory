---
type: result
summary: On a single-index target with a Hölder-smooth link, the wavelet series estimator has worst-case prediction error at least of a dimension-carrying order, slower than the network rate.
rigor: proved
kind: theorem
provenance: published
source: "[[schmidt2020nonparametric]]"
locator: "Theorem 4"
assumes: ["[[Target in a Holder ball of a composition class]]", "[[Inputs uniform on a compact cube]]", "[[Wavelet series estimator with empirical coefficients]]"]
independent-of: [initialization, objective, regime]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Nonparametric regression with deep networks]]"]
review: draft
---

Let the target be the single-index function

$$f^\star(x) = h\Bigl(\sum_{r=1}^{d} x_r\Bigr)$$

with the link $h$ in a Hölder ball of smoothness $\alpha$ and radius $A$ on the interval $[0,d]$, for some $0 < \alpha \le 1$, and let the inputs be uniform on $[0,1]^d$. Let $\hat f_n$ be the wavelet series estimator of the source: a truncated expansion in a compactly supported wavelet basis with empirical coefficients. Then, for any $0 < \alpha \le 1$ and any Hölder radius $A > 0$, the worst-case prediction error over the targets of the class satisfies

$$\sup_{f^\star} R(\hat f_n, f^\star) \gtrsim n^{-\frac{2\alpha}{2\alpha + d}},$$

where the implicit constant is positive; the source writes the bound with this symbol, which reads "at least up to an implicit constant", and does not say what that constant depends on. The rate carries the dimension $d$ in its exponent. The deep network estimator of [[A near-empirical-risk-minimum deep ReLU estimator attains the compositional rate]] attains $n^{-2\alpha/(2\alpha+1)}$ on the same class, which is polynomially faster.

```quote
#### Theorem 4 . If $\widehat{f}_{n}$ denotes the wavelet estimator (15) for a compactly supported wavelet $\psi$ and an arbitrary index set $I,$ then, for any $0<\alpha\leq 1$ and any Hölder radius $K>0,$ [...] $R(\widehat{f}_{n},f_{0})\gtrsim n^{-\frac{2\alpha}{2\alpha+d}}.$
```

> [!notation]
> - $\alpha$ — the Hölder smoothness index of the link, at most one.
> - $h$ — the link function of the single-index target, in the Hölder ball of smoothness $\alpha$ on the interval $[0,d]$.

## Proof

The source's Section 5, with the proof in its Lemma 2 and Theorem 4. The proof constructs, for every resolution, a target of the class whose wavelet coefficients at a set of multi-indices equal a nonzero constant depending only on the wavelet and on the dimension times a power of two that carries the dimension and the smoothness; for the wavelet estimator with empirical coefficients and an arbitrary truncation the risk is then at least the sum of the squared coefficients that the truncation drops, balanced against the variance of the empirical coefficients, which gives the stated rate.

## Remarks

- The source writes the target with a subscript zero and the Hölder radius with the letter `K`; this note writes $f^\star$ and $A$.
- The bound is for the wavelet series estimator with empirical coefficients and an arbitrary truncation index set; it is not a minimax lower bound over all estimators, and it does not exclude a better wavelet-type method outside this family.
- The result is a comparison of one classical estimator family with the network estimator on one function class; it is the source's example of a class on which a deep network outperforms wavelet series estimators (Section 5).
- The exponent $2\alpha/(2\alpha+d)$ is the rate that a worst-case function of $d$ variables with $\alpha$ bounded derivatives carries; the network rate $2\alpha/(2\alpha+1)$ does not, and the gap between the two is the content of the comparison.