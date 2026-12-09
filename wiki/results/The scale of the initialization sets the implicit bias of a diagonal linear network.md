---
type: result
summary: In the diagonal linear network, gradient flow on the squared loss converges to the minimum Q-alpha solution of the interpolation problem, and Q-alpha interpolates between the squared l2 norm at large scale and the l1 norm at small scale.
rigor: proved
kind: theorem
provenance: published
source: "[[woodworth2020kernel]]"
locator: "Theorem 1 and Theorem 2"
assumes: ["[[Matrix factorization regression]]", "[[Squared loss]]", "[[Convergence to a global minimum that fits the data]]", "[[Gradient flow (definition)]]"]
independent-of: [data]
shows: ["[[Implicit bias]]"]
models: ["[[Diagonal linear network]]"]
review: draft
---

Consider the diagonal linear network with the squared parameterization $\langle c, x \rangle = \langle w_+^2 - w_-, x \rangle$, initialized at $\alpha \mathbf{1}$ with $\alpha > 0$, and trained on $n \ll d$ training inputs $X$ with labels $y$ by [[Gradient flow (definition)|gradient flow]] on the [[Squared loss]], converging to a solution $X c^\infty_\alpha = y$. Then

$$c^\infty_\alpha = \arg\min_{c} \; Q_\alpha(c) \quad \text{subject to} \quad X c = y ,$$

where the regularizer

$$Q_\alpha(c) = \alpha^2 \sum_{i=1}^{d} q\!\bigl(c_i / \alpha^2\bigr), \qquad q(z) = \int_0^z \operatorname{arcsinh}(\xi/2)\, \mathrm{d}\xi$$

It interpolates between the two norms: as $\alpha \to \infty$, $Q_\alpha$ is proportional to the squared $\ell_2$ norm, and as $\alpha \to 0$, $Q_\alpha(c)/\log(1/\alpha^2)$ converges to the $\ell_1$ norm. Moreover, for every $0 < \zeta < d$, a polynomially large $\alpha$ makes $c^\infty_\alpha$ within a factor $1 + \zeta$ of the minimum $\ell_2$-norm solution, while an exponentially small $\alpha$ in $d$ is needed to reach the same accuracy in the minimum $\ell_1$-norm solution.

The scale of the initialization selects the interpolant that training reaches: the large-scale limit is the kernel solution, the minimum norm of the reproducing kernel Hilbert space of the initial kernel, and the small-scale limit is a sparse solution that no kernel's norm selects.

> [!notation]
> - $\alpha$ — the scale of the output: the factor by which the output of the model is multiplied before the loss is applied.
> - $Q_\alpha$ — the regularizer that the gradient flow limit minimizes, for the initialization scale $\alpha$.
> - $q$ — the scalar function of which the regularizer is a sum.
> - $z$ — the argument of $q$: the coefficient $c_i$ divided by $\alpha^2$.
> - $\xi$ — the dummy variable of the integral that defines $q$.
> - $\operatorname{arcsinh}$ — the inverse hyperbolic sine.
> - $c^\infty_\alpha$ — the limit of the gradient flow, written in the coefficients of the linear predictor.
> - $\zeta$ — the accuracy that the finite-scale bounds guarantee.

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

- The theorem assumes that the gradient flow converges to an interpolating solution, the condition [[Convergence to a global minimum that fits the data]]; for this model with $n < d$ the flow does converge, as the source argues from earlier work.
- The source writes the model as a "squared parameterization" and this wiki calls the matrix factorization model it instantiates [[Matrix factorization regression|matrix factorization regression]].
- The shape of the initialization does not change the small-scale limit: the source shows that for a general initialization with no zero entries the limit of $Q_\alpha$ is again proportional to the $\ell_1$ norm, while the large-scale limit depends on the shape (Section 5 of [[woodworth2020kernel]]).
- On the tension between the two limits: the sparse solution generalizes from $\Omega(r^\star \log d)$ samples where the kernel solution needs $\Omega(d)$, but the point $\alpha = 0$ is a saddle, so reaching the sparse regime slows optimization (Section 4 of [[woodworth2020kernel]]).