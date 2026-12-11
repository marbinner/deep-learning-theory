---
type: result
summary: In the diagonal linear network, gradient flow on the squared loss converges to the minimum Q-alpha solution of the interpolation problem, and Q-alpha interpolates between the squared l2 norm at large scale and the l1 norm at small scale.
rigor: proved
kind: theorem
provenance: published
source: "[[woodworth2020kernel]]"
locator: "Theorem 1 and Theorem 2"
assumes: ["[[Diagonal linear network (definition)]]", "[[Squared loss]]", "[[Convergence to a global minimum that fits the data]]", "[[Gradient flow (definition)]]", "[[Uniform initialization of a diagonal linear network]]", "[[More parameters than samples]]"]
independent-of: [data, target]
shows: ["[[Implicit bias]]"]
models: ["[[Diagonal linear network]]"]
review: draft
---

Consider the diagonal linear network with the squared parameterization $\langle c, x \rangle = \langle w_+^2 - w_-^2, x \rangle$, initialized at $\alpha \mathbf{1}$ with $\alpha > 0$, and trained on $n \ll d$ training inputs $X$ with labels $y$ by [[Gradient flow (definition)|gradient flow]] on the [[Squared loss]], converging to a solution $X c^\infty_\alpha = y$. Then

$$c^\infty_\alpha = \arg\min_{c} \; Q_\alpha(c) \quad \text{subject to} \quad X c = y ,$$

where the regularizer

$$Q_\alpha(c) = \alpha^2 \sum_{i=1}^{d} q\!\bigl(c_i / \alpha^2\bigr), \qquad q(z) = \int_0^z \operatorname{arcsinh}(\xi/2)\, \mathrm{d}\xi$$

It interpolates between the two norms: as $\alpha \to \infty$, $Q_\alpha$ is proportional to the squared $\ell_2$ norm, and as $\alpha \to 0$, $Q_\alpha(c)/\log(1/\alpha^2)$ converges to the $\ell_1$ norm. Moreover, for every $0 < \zeta < d$, a polynomially large $\alpha$ makes $\lVert c^\infty_\alpha \rVert_2^2$ within a factor $1 + \zeta$ of $\lVert \beta_{\ell_2}^\star \rVert_2^2$, while an exponentially small $\alpha$ suffices for $\lVert c^\infty_\alpha \rVert_1$ within the same factor. An exponentially small $\alpha$ is also necessary for $Q_\alpha$ to be proportional to the $\ell_1$ norm for every unit vector at once, which the source notes indicates that $\alpha$ must be exponentially small to approximate the $\ell_1$ solution for certain problems.

The scale of the initialization selects the interpolant that training reaches. At this initialization the tangent kernel is a scaling of the inner-product kernel, so the large-scale limit is the minimum-$\ell_2$-norm interpolant, the minimum-norm solution of the reproducing kernel Hilbert space of that kernel, while the small-scale limit is the minimum-$\ell_1$-norm interpolant, a norm that no kernel's reproducing kernel Hilbert space selects.

> [!notation]
> - $\alpha$ — the scale of the output: the factor by which the output of the model is multiplied before the loss is applied.
> - $q$ — the coordinate function of the regularizer $Q_\alpha$, a function of one variable.
> - $z$ — the argument of $q$: the coefficient $c_i$ divided by $\alpha^2$.
> - $\xi$ — the dummy variable of the integral that defines $q$.
> - $\operatorname{arcsinh}$ — the inverse hyperbolic sine.
> - $c^\infty_\alpha$ — the limit of the gradient flow at scale $\alpha$, written in the coefficients of the linear predictor.
> - $\zeta$ — the accuracy that the finite-scale bounds guarantee.
> - $r^\star$ — the number of nonzero entries of the target coefficient vector.
> - $\beta_{\ell_2}^\star$ — the minimum $\ell_2$-norm interpolant, the solution the kernel regime reaches.

```quote
#### Theorem 1 (Special case: $\mathbf{w}_{0}=\mathbf{1}$) .

For any $0<\alpha<\infty$, if the gradient flow solution $\bm{\beta}^{\infty}_{\alpha,\mathbf{1}}$ for the squared parameterization model in eq. (3) satisfies $X\bm{\beta}^{\infty}_{\alpha,\mathbf{1}}=\mathbf{y}$, then

$$\bm{\beta}^{\infty}_{\alpha,\mathbf{1}}=\argmin_{\bm{\beta}}Q_{\alpha}\left(\bm{\beta}\right)\ \textrm{s.t.}\ X\bm{\beta}=\mathbf{y},$$

(4)

where $Q_{\alpha}\left(\bm{\beta}\right)=\alpha^{2}\sum_{i=1}^{d}q\left(\frac{\bm{\beta}_{i}}{\alpha^{2}}\right)$ and $q(z)=\int_{0}^{z}\arcsinh\left(\frac{u}{2}\right)du=2-\sqrt{4+z^{2}}+z\arcsinh\left(\frac{z}{2}\right)$.
```

## Proof

In the source, Section 4, Theorem 1 and Theorem 2, proved in Appendices C and D: the gradient flow keeps the solution in a one-parameter family, the Karush–Kuhn–Tucker conditions of the $Q_\alpha$ problem are matched along it, and the asymptotics of $q$ at zero and at infinity give the two limits.

## Remarks

- The theorem assumes that the gradient flow converges to an interpolating solution, the condition [[Convergence to a global minimum that fits the data]]; the source assumes this and says proving it "is challenging and is not our focus" (Section 2), and the article [[Diagonal linear network]] says the same.
- The theorem is stated for the uniform initialization $w_+(0) = w_-(0) = \alpha \mathbf{1}$, the condition [[Uniform initialization of a diagonal linear network]]; the source states a separate theorem for a general initialization with no zero entries, whose regularizer is $Q_{\alpha,w_0}$ rather than $Q_\alpha$ (Section 4 of [[woodworth2020kernel]]). The regime is the underdetermined one, $n \ll d$, which the source studies throughout (Section 4); [[More parameters than samples]] is the condition it implies.
- The source writes the model as a "squared parameterization" and this wiki calls the matrix factorization model it instantiates [[Matrix factorization regression|matrix factorization regression]].
- The shape of the initialization does not change the small-scale limit: the source shows that for a general initialization with no zero entries the limit of $Q_\alpha$ is again proportional to the $\ell_1$ norm, while the large-scale limit depends on the shape (Section 5 of [[woodworth2020kernel]]).
- On the tension between the two limits: the sparse solution generalizes from $\Omega(r^\star \log d)$ samples where the kernel solution needs $\Omega(d)$, but the point $\alpha = 0$ is a saddle, so reaching the sparse regime slows optimization (Section 4 of [[woodworth2020kernel]]). The sparse target there is the condition [[sparse target coefficients]].