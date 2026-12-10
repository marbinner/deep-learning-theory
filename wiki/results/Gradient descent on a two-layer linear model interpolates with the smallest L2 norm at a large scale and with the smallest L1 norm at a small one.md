---
type: result
summary: On a diagonal linear model with a squared parameterization, the gradient flow interpolant has the smallest L2 norm at a large initialization scale and the smallest L1 norm at a small one, with different sample complexity.
rigor: proved
kind: theorem
provenance: published
source: "[[woodworth2020kernel]]"
locator: "Theorem 1"
assumes: ["[[Diagonal linear network (definition)]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
independent-of: [regime, initialization]
about: ["[[Limitations of the kernel regime]]"]
models: ["[[Linear regression]]"]
uses: ["[[Minimum-norm least squares estimator]]"]
review: draft
---

Consider the [[diagonal linear network]] of [[woodworth2020kernel]]: a linear predictor whose parameters $w$ enter through their squares,

$$f(w, x) = \sum_{j=1}^{d} \bigl( w_{+,j}^2 - w_{-,j}^2 \bigr) x_j ,$$

with $n < d$ training inputs $x_1, \dots, x_n$, labels $y_1, \dots, y_n$ that an exact fit reproduces, and [[gradient flow (definition)|gradient flow]] from an initialization at scale $s_0 > 0$, so that the parameters start at $s_0$ times a fixed vector with no zero entries. Take the [[squared loss]].

Then, as long as the gradient flow reaches an exact fit, the coefficient vector it ends at is the minimizer of a penalty $Q_{s_0}$ over the exact fits: the one with the smallest $\ell_2$ norm in the limit $s_0 \to \infty$ and the one with the smallest $\ell_1$ norm in the limit $s_0 \to 0$. The source shows that on a sparse target the $\ell_1$ interpolant generalizes with $n = \Omega(r^\star \log d)$ samples and the $\ell_2$ interpolant needs $n = \Omega(d)$ (Section 4), under [[sparse target coefficients]].

```quote
In contrast, from Corollary $2$ in Gunasekar et al. [12], as $\alpha\to 0$, gradient flow leads instead to a rich limit of $\ell_{1}$ minimization, i.e., $\lim_{\alpha\rightarrow 0}\bm{\beta}_{\alpha,\mathbf{1}}^{\infty}=\bm{\beta}^{*}_{\ell_{1}}\coloneqq\argmin_{X\bm{\beta}=y}\|\bm{\beta}\|_{1}$.
[...]
For any $0<\alpha<\infty$, if the gradient flow solution $\bm{\beta}^{\infty}_{\alpha,\mathbf{1}}$ for the squared parameterization model in eq. (3) satisfies $X\bm{\beta}^{\infty}_{\alpha,\mathbf{1}}=\mathbf{y}$, then
$$\bm{\beta}^{\infty}_{\alpha,\mathbf{1}}=\argmin_{\bm{\beta}}Q_{\alpha}\left(\bm{\beta}\right)\ \textrm{s.t.}\ X\bm{\beta}=\mathbf{y},$$
where $Q_{\alpha}\left(\bm{\beta}\right)=\alpha^{2}\sum_{i=1}^{d}q\left(\frac{\bm{\beta}_{i}}{\alpha^{2}}\right)$ and
$q(z)=\int_{0}^{z}\arcsinh\left(\frac{u}{2}\right)du=2-\sqrt{4+z^{2}}+z\arcsinh\left(\frac{z}{2}\right)$.
[...]
In the rich limit, $N=\Omega(r^{*}\log d)$ samples suffices for $\bm{\beta}_{\ell_{1}}^{*}$ to generalize well. On the other hand, even though we can fit the training data perfectly well, the kernel regime solution $\bm{\beta}_{\ell_{2}}^{*}$ would not generalize at all with this sample size ($N=\Omega(d)$ samples would be needed), see Figure 1(c).
```

> [!notation]
> - $s_0$ — the scale of the initialization: the parameters start at $s_0$ times a fixed vector with no zero entries. The source writes `α`.
> - $Q_{s_0}$ — the penalty that the gradient flow selects the smallest of among the exact fits. The source writes `Q_α`.
> - $q$ — the coordinate function of the penalty, a function of one variable.
> - $z$ — the variable of the coordinate function $q$; in the penalty it is the ratio of a coefficient to the square of the initialization scale.
> - $u$ — the variable of integration in the definition of $q$.

## Proof

In the source, Section 4: Theorem 1 computes $Q_{s_0}$ for the initialization $w_0 = \mathbf{1}$ and its general case for any $w_0$ with no zero entries, by solving the differential equation that the Karush–Kuhn–Tucker conditions of the minimizer impose; Theorem 2 quantifies how large $s_0$ must be to reach the $\ell_2$ solution and how small to reach the $\ell_1$ one; the sparse-regression comparison follows from Corollary 2 of Gunasekar et al. as the source reports it.

## Remarks

- The source writes `N` for the sample size; this wiki writes $n$ ([[Notation for data and models]]). The target has $r^\star$ nonzero coefficients ([[sparse target coefficients]]).
- The source writes the initialization scale `α` and the penalty `Q_α`; this note writes $s_0$ and $Q_{s_0}$ because [[A model whose output vanishes at initialization stays in its linearization as the output scale grows]] uses `α` for the scale by which the model output is multiplied, which is a different quantity.
- The statement is about which interpolant gradient flow reaches, and about the sample complexity of the two limits; it says nothing about whether a trained network of finite width reaches either limit, and nothing about optimization: the source notes that the parameters at zero are a saddle point, so an exponentially small $s_0$ makes escape from near zero slow (Section 4).
- This is the diagonal case of the transition that the source studies in the matrix factorization of its Section 6, where the width plays the same role as the scale.
