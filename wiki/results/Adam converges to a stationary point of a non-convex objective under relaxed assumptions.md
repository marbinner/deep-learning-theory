---
type: result
summary: Under sub-quadratic smoothness, an objective bounded below and centered gradient noise that is bounded or sub-Gaussian, Adam reaches an average squared gradient norm below any target at a dimension-free gradient complexity.
rigor: proved
kind: theorem
provenance: published
source: "[[li2023convergence]]"
locator: "Theorems 4.1 and 4.2"
assumes: ["[[Adam]]", "[[Sub-quadratic smoothness of the objective]]", "[[Objective bounded below by its smallest value]]", "[[Bounded gradient noise]]"]
independent-of: [data, target, architecture, initialization, regime]
uses: ["[[Average squared gradient norm of the iterates]]"]
about: ["[[Convergence of adaptive methods]]"]
review: draft
---

Run [[Adam]] on a non-convex stochastic objective $\mathcal{L}$ that is differentiable, closed on its domain and bounded below, whose local smoothness obeys [[Sub-quadratic smoothness of the objective|sub-quadratic smoothness]] with power $\rho < 2$, and whose gradient noise is centered and either almost surely bounded or sub-Gaussian ([[Bounded gradient noise]]). Choose the first-moment parameter, the second-moment parameter and the step size as the theorem directs — the weight $\beta$ on the new gradient (the source's parameter, which is $1 - \beta_1$ in the wiki's Adam notation) and the step size are of order the square of the target accuracy, and there is no restriction on the second-moment parameter — and run for $T$ steps, $T = \max\{1/\beta^2, C_2 \Delta_1 G / (\eta \varepsilon^2)\}$, the maximum of the inverse square of the weight on the new gradient and the initial sub-optimality gap times the gradient bound over the step size times the square of the target accuracy. Then with probability at least $1 - \delta$, the gradients along the run stay bounded by a constant $G$ that depends on the problem constants and the initial sub-optimality gap but not on the target accuracy, and the [[Average squared gradient norm of the iterates]] obeys

$$\frac{1}{T} \sum_{1 \le t \le T} \lVert \nabla_\theta \mathcal{L}(\theta_t) \rVert^2 \le \varepsilon^2 ,$$

so the gradient complexity is $O(\varepsilon^{-4})$ and does not depend on the dimension $p$. Theorem 4.2 states the same conclusion with the almost-sure bound on the noise replaced by the sub-Gaussian condition, at a complexity of $O(\varepsilon^{-4} \log^q(1/\varepsilon))$ with $q = \max\{3, (9 + 2\rho)/4\} < 3.25$.

```quote
Theorem 4.1. Suppose Assumptions 1, 2, and 3 hold. Denote $\iota:=\log(1/\delta)$ for any $0<\delta<1$. Let $G$ be a constant satisfying $G\geq\max\left\{2\lambda,2\sigma,\sqrt{C_{1}\Delta_{1}L_{0}},(C_{1}\Delta_{1}L_{\rho})^{\frac{1}{2-\rho}}\right\}$. Choose
```

> [!notation]
> - $\beta$ — the weight on the new gradient in the source's parameterization of Adam, equal to $1 - \beta_1$ in the wiki's notation.
> - $\varepsilon$ — the target accuracy on the average squared gradient norm.
> - $\delta$ — the failure probability of the bound.
> - $G$ — the bound on the gradient norm along the trajectory, which the theorem proves exists.
> - $\Delta_1$ — the initial sub-optimality gap, the loss at the first iterate minus the smallest value.
> - $C_2$ — one of the theorem's large enough constants, which the bound on $T$ depends on.
> - $q$ — the exponent of the logarithmic factor of the sub-Gaussian rate, $q = \max\{3, (9 + 2\rho)/4\}$.

## Proof

The source proves it in its Appendix C. The key step is a contradiction argument that bounds the gradients along the trajectory: sub-quadratic smoothness plus the boundedness of the objective from below keeps the iterates in the region where the smoothness constant is effective, and once the gradients are bounded the analysis reduces to controlling the second-moment estimate and the step size.

## Remarks

- The conclusion is about the average squared gradient norm, not about the direction or the limit of the iterates: a small average says the run visits near [[Critical point|critical points]] on average, and the source proves no convergence to a particular point.
- The bound depends explicitly on the constant $\xi$ in the denominator of Adam, as $\xi^{-2}$, unlike earlier analyses whose rates depend polynomially on the dimension instead. The paper weighs the two dependencies as a belief — independence on the dimension is better than dependence on $\xi$, because the dimension is fixed by the architecture while $\xi$ is a hyperparameter that can be tuned — and reports that on CIFAR-10, with the source's weight $\beta = 0.9$ on the new gradient, its weight $0.999$ on the new squared gradient and the step size $0.001$, the test error is not very sensitive to $\xi$: raising it up to $0.01$ makes only minor differences. The experiment is not run under the theorem's hyperparameters and is not evidence about them.
- The gradient noise is assumed almost surely bounded or sub-Gaussian with a known scale; the source leaves the standard bounded-variance assumption as future work.
- The step size and the weight on the new gradient must be chosen of order $\varepsilon^2$, so the first-moment decay rate $1 - \beta$ is close to one rather than small; the theorem is a guarantee, not a recommendation of hyperparameters.
- The paper appeared at NeurIPS 2023 (Advances in Neural Information Processing Systems 36).