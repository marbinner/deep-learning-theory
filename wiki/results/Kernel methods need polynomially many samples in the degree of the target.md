---
type: result
summary: With inputs uniform on the sphere, any rotationally invariant kernel method needs a sample size that grows as a power of the dimension to learn a target with a component above a given polynomial degree.
rigor: proved
kind: theorem
provenance: published
source: "[[ghorbani2021linearized]]"
locator: "Theorem 3"
assumes: ["[[Inputs uniform on the sphere]]"]
frameworks: ["[[Neural tangent kernel]]"]
review: draft
---

Let the inputs be [[inputs uniform on the sphere]] of radius $\sqrt{d}$ and let the labels be $y_i = f^\star(x_i)$, with no noise. Let $K(x, x') = h(x^\top x' / d)$ be a rotationally invariant kernel whose radial function is square integrable on the sphere, and let $R_K(f^\star, X)$ be the smallest population squared error of a function in the span of the kernel evaluated at the $n$ samples. If $n \le d^{k+1-\gamma}$ for an integer $k$ and some $\gamma > 0$, then, with probability tending to one as $d \to \infty$, for any $\zeta > 0$,

$$\Bigl| R_K(f^\star, X) - R_K(P_{\le k} f^\star, X) - \lVert P_{> k} f^\star \rVert_{L_2}^2 \Bigr| \le \zeta \lVert f^\star \rVert_{L_2} \lVert P_{> k} f^\star \rVert_{L_2},$$

where $P$ is the orthogonal projection of a function onto the polynomials of a given degree on the sphere.

> [!notation]
> - $h$ — the radial function of the kernel: $K(x, x') = h(x^\top x' / d)$.
> - $\gamma$ — a positive constant, however small.
> - $\zeta$ — the relative accuracy of the decomposition.
> - $P$ — the orthogonal projection onto the polynomials of a given degree on the sphere, $P_{\le k}$ onto degree at most $k$ and $P_{> k}$ onto degree greater than $k$.

## Proof

In the source, Section 3.1: identify the $n$ inputs with the $n$ feature vectors in the decomposition for random features, Theorem 1(a).

## Remarks

- The source writes `H` for the kernel and `R_H` for its risk; this page writes $K$ and $R_K$ because $H$ is the Hessian in this wiki's notation. It writes `f_d` for the target, which may depend on the dimension, and `\ell` for the degree, which is $k$ here because $\ell$ is the loss.
- The error therefore contains the squared norm of the high-degree part of the target, which is the approximation error of regression on polynomials of degree at most $k$: the kernel can use higher-degree components only when $n$ grows like $d^{k+1}$.
- The neural tangent kernel of a fully connected network with Gaussian initialization is rotationally invariant, so the theorem applies to it. The source states that in the neural tangent regime a target with no projection on low-degree polynomials cannot outperform the trivial predictor unless $n \ge d^{k+1-\gamma}$ (Section 1.4).
