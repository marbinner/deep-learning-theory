---
type: result
summary: With inputs uniform on the sphere and noiseless labels, any rotationally invariant kernel method fails to learn a target with a component above degree $k$ unless its sample size reaches $d^{k+1}$ up to a sub-polynomial factor.
rigor: proved
kind: theorem
provenance: published
source: "[[ghorbani2021linearized]]"
locator: "Theorem 3"
assumes: ["[[Inputs uniform on the sphere]]", "[[Noiseless labels]]", "[[Rotationally invariant kernel with a square-integrable radial function]]"]
frameworks: ["[[Neural tangent kernel]]"]
review: draft
---

Let the inputs be [[inputs uniform on the sphere]] of radius $\sqrt{d}$, independent of one another, and let the labels be $y_i = f^\star(x_i)$, with no noise — the noiseless case of the data model of the source's Section 3, which carries label noise — where $f^\star$ may itself depend on the dimension $d$. Let $K(x, x') = h(x^\top x' / d)$ be a [[Rotationally invariant kernel with a square-integrable radial function|rotationally invariant kernel]]: its radial function satisfies the source's condition $h(\langle e_1, \cdot \rangle/\sqrt{d}) \in L_2(\mathbb{S}^{d-1}(\sqrt{d}))$, square integrability of $h$ against the one-dimensional projection of the uniform measure on the sphere, not against the measure on the sphere itself. Let $R_K(f^\star, X)$ be the smallest population squared error of a function in the span of the kernel evaluated at the $n$ samples. Let $k$ be an integer and let $n \le d^{k+1-\gamma_d}$, where $\gamma_d$ is any sequence with $\gamma_d^2 \log d \to \infty$; in particular, $n \le d^{k+1-\gamma}$ suffices for any fixed $\gamma > 0$. Then, with probability tending to one as $d \to \infty$, for any $\zeta > 0$,
$$\Bigl| R_K(f^\star, X) - R_K(P_{\le k} f^\star, X) - \lVert P_{> k} f^\star \rVert_{L_2}^2 \Bigr| \le \zeta \lVert f^\star \rVert_{L_2} \lVert P_{> k} f^\star \rVert_{L_2},$$

where $P$ is the orthogonal projection of a function onto the polynomials of a given degree on the sphere.

```quote
Let $\{f_{d}\in L^{2}(\mathbb{S}^{d-1}(\sqrt{d}))\}_{d\geq 1}$ be a sequence of functions, ${\bm{x}}_{i}\sim_{iid}{\sf Unif}(\mathbb{S}^{d-1}(\sqrt{d}))$ with $y_{i}=f_{d}({\bm{x}}_{i})$. Assume $h_{n}(\langle{\bm{e}}_{1},\,\cdot\,\rangle/\sqrt{d})\in L^{2}(\mathbb{S}^{d-1}(\sqrt{d}))$. Then for any $\varepsilon>0$, with high probability as $d\to\infty$, we have

$\displaystyle\left|R_{H}(f_{d},{\bm{X}})-R_{H}({\mathsf{P}}_{\leq\ell}f_{d},{\bm{X}})-\|{\mathsf{P}}_{>\ell}f_{d}\|_{L^{2}}^{2}\right|\leq\varepsilon\|f_{d}\|_{L^{2}}\|{\mathsf{P}}_{>\ell}f_{d}\|_{L^{2}}.$

[...]

Assume $n\leq d^{\ell+1-\delta_{d}}$ for a fixed integer $\ell$ and any sequence $\delta_{d}$ such that $\delta_{d}^{2}\log d\to\infty$ (in particular, $n\leq d^{\ell+1-\delta}$ is sufficient for any fixed $\delta>0$).

[...]

Consider any regression method of the form

$\displaystyle\hat{f}_{\lambda}=\arg\min_{f}\left\{\sum_{i=1}^{n}\ell(y_{i},f({\bm{x}}_{i}))+\lambda\|f\|_{H}^{2}\right\}\,,$

[...]

We are therefore led to define the following data-dependent prediction risk function for kernel methods

$\displaystyle R_{H}(f_{\star},{\bm{X}})\equiv\min_{{\bm{a}}}\mathbb{E}_{\bm{x}}\Big\{\Big(f_{\star}({\bm{x}})-\sum_{i=1}^{n}a_{i}h_{d}(\langle{\bm{x}}_{i},{\bm{x}}\rangle/d)\Big)^{2}\Big\}.$
```

> [!notation]
> - $h$ — the radial function of the kernel: $K(x, x') = h(x^\top x' / d)$; the source writes it `h_d`, which may depend on the dimension.
> - $\gamma_d$ — any sequence with $\gamma_d^2 \log d \to \infty$; the source writes it `\delta_d`. In place of it the bound $d^{k+1-\gamma}$ holds for any fixed $\gamma > 0$, however small, which the source records as a sufficient case.
> - $\zeta$ — the relative accuracy of the decomposition.
> - $P$ — the orthogonal projection onto the polynomials of a given degree on the sphere, $P_{\le k}$ onto degree at most $k$ and $P_{> k}$ onto degree greater than $k$.

## Proof

In the source, Section 3.1: Theorem 1(a) applies with the substitution `sigma_d(u) = h_d(u/sqrt d)` and $w_i = x_i/\sqrt{d}$, under which $R_H(f_d, X) = R_{\mathrm{RF}}(f_d, W)$, and Eq. (3) of Theorem 1(a) is the claim.

## Remarks

- The source writes `H` for the kernel and `R_H` for its risk; this page writes $K$ and $R_K$ because $H$ is the Hessian in this wiki's notation. It writes `f_d` for the target, which may depend on the dimension, and `\ell` for the degree, which is $k$ here because $\ell$ is the loss.
- The error contains the squared norm of the high-degree part of the target. As the source says of the same decomposition in its Theorem 1(a), for the random features model at a finite number of neurons, the second contribution "is simply the risk achieved by linear regression with respect to polynomials of degree at most $\ell$" (Eq. (5) and the paragraph after it), and the same reading applies to the kernel risk of Eq. (17). The source states no more than the one-sided statement of Theorem 3 about the sample size: what happens once $n$ grows beyond $d^{k+1}$ is not settled by it. The source's Section 3.5 conjectures, for random features regression with a finite $n$ and a finite number of neurons and the ridge penalty of its Eq. (26), that the limiting factor is the smaller of the two, and leaves that conjecture to future work ([[The limiting factor in the random features model is the smaller of the number of samples and the number of neurons]]).
- The neural tangent kernel of a fully connected network whose weights are initialized as independent centered Gaussians, with a variance that depends only on the layer, is rotationally invariant, so the theorem applies to it. The source draws a consequence of its two kernel theorems for the neural tangent regime (Section 1.4): a target with vanishing projection onto polynomials of degree at most $k$ cannot be predicted better than the trivial predictor unless the sample size satisfies $n \ge d^{k+1-\gamma}$. The consequence is drawn for sample sizes in the window $d^{k+\gamma} \le n \le d^{k+1-\gamma}$, where its Theorem 4 places the error of kernel ridge regression, and the source gives the target $x_1^3 - 3x_1$ as its example: it cannot be outperformed by the trivial predictor unless $n \ge d^{3-\gamma}$.
