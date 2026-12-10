---
type: result
summary: Nesterov's accelerated gradient trains an over-parameterized two-layer ReLU network with a fixed random output layer on the square loss at a linear rate whose condition-number dependence is a square root.
rigor: proved
kind: theorem
provenance: published
source: "[[liu2022provable]]"
locator: "Theorem 1"
assumes: ["[[Two-layer ReLU network (definition)]]", "[[Squared loss]]", "[[Fixed random output layer]]", "[[Nesterov accelerated gradient update]]", "[[Polynomially wide network]]", "[[Small constant learning rate]]", "[[Distinct inputs for a positive-definite tangent kernel]]"]
independent-of: [target]
models: ["[[Two-layer network]]"]
about: ["[[Momentum]]"]
review: draft
---

Let the model be a [[two-layer ReLU network (definition)]] of width $m$ with a [[fixed random output layer]], trained on the [[squared loss]] by the [[Nesterov accelerated gradient update|Nesterov accelerated gradient update]], and let $\bar{H}$ be the [[Neural tangent kernel (definition)|neural tangent kernel]] matrix at initialization, which is strictly positive definite because the $n$ training inputs are [[Distinct inputs for a positive-definite tangent kernel|pairwise distinct]]. Define

$$\mu_{\min} = \tfrac{3}{4} \lambda_{\min}(\bar{H}), \qquad \mu_{\max} = \lambda_{\max}(\bar{H}) + \tfrac{\mu_{\min}}{4}, \qquad \kappa = \tfrac{4}{3} \kappa(\bar{H}) + \tfrac{1}{3},$$

where $\kappa(\bar{H})$ is the condition number of $\bar{H}$. Suppose the width satisfies $m = \Omega\bigl(\mu_{\min}^{-2} n^4 \kappa^2 \log^3(n/\delta)\bigr)$, the learning rate is $\eta = 1/(2\mu_{\max})$ and the momentum parameter is $\beta = \frac{3\sqrt{\kappa}-2}{3\sqrt{\kappa}+2}$. Then with probability at least $1 - \delta$ over the random initialization, the residual error $\xi_t$ of NAG satisfies

$$\left\lVert \begin{bmatrix} \xi_t \\ \xi_{t-1} \end{bmatrix} \right\rVert \le \Bigl(1 - \frac{1}{2\sqrt{\kappa}}\Bigr)^{t} \, 24\sqrt{\kappa} \left\lVert \begin{bmatrix} \xi_0 \\ \xi_{-1} \end{bmatrix} \right\rVert.$$

The prefactor is $24\sqrt{\kappa}$, which is twice the constant $12\sqrt{\kappa}$ that the source names. The training error decays linearly at the rate $1 - \frac{1}{2\sqrt{\kappa}}$, and the parameters stay within $O(1/\sqrt{m})$ of their initialization, so the network stays in its linearization.

```quote
Define $\lambda=\frac{3\lambda_{min}(\bar{\bm{H}})}{4}$, $\lambda_{max}=\lambda_{max}(\bar{\bm{H}})+\frac{\lambda}{4}$ and ${\kappa}=\frac{4}{3}\kappa(\bar{\bm{H}})+\frac{1}{3}$. Assume $\mathbf{w}_{0}^{r}\sim N(0,I_{d})$ and $a^{r}\sim Rademacher(1/2)$ for all $r\in[m]$. Suppose the number of the nodes in the hidden layer is $m=\Omega(\lambda^{-2}n^{4}\kappa^{2}log^{3}(n/\delta))$. [...] with probability at least $1-\delta$ over the random initialization, the residual error for NAG at any iteration $t$ satisfies.
```

> [!notation]
> - $\bar{H}$ — the neural tangent kernel matrix at initialization, the limit of the kernel of the network of width $m$ as $m$ grows. The source writes `\bar{\bm{H}}`.
> - $\mu_{\min}$, $\mu_{\max}$ — three quarters of the smallest eigenvalue of $\bar{H}$, and the largest eigenvalue of $\bar{H}$ plus that quarter. The source writes `\lambda` and `\lambda_{max}` for these; the wiki reserves those for the penalty strength and the largest eigenvalue of a Hessian, so this note writes them with a mu.
> - $\kappa$ — the condition number of $\bar{H}$ up to affine constants, $\frac{4}{3} \kappa(\bar{H}) + \frac{1}{3}$.
> - $\xi_t$ — the residual error of NAG at step $t$: the vector of the differences between the predictions and the labels.
> - $\delta$ — the failure probability; the bound holds with probability at least $1 - \delta$.

## Proof

The source proves it in Section 4 and Appendix E, by writing the residual error as a linear recursion driven by the neural tangent kernel matrix at initialization, bounding the change of the parameters with the width, and applying a scalar recursion for the two-step NAG update.

## Remarks

- The result is for one architecture, a two-layer fully connected ReLU network with a fixed random output layer, the squared loss, deterministic full-batch training and a specific width bound; it is not a statement about deep networks or stochastic training.
- The rate $1 - \frac{1}{2\sqrt{\kappa}}$ improves the condition-number dependence of gradient descent, $(1-\Theta(1/\kappa))^t$, by a square root, and is comparable to the heavy ball rate $(1-\frac{1}{4\sqrt{\kappa}})^t$ that the source quotes from an earlier paper; the source proves only the NAG rate.
- The condition number is that of the neural tangent kernel matrix at initialization, which for this architecture is a fixed function of the inputs and does not depend on the labels or the target.
- [[Heavy ball momentum enters the benign region of phase retrieval faster than gradient descent]] and [[Heavy ball momentum enters the benign region of the cubic-regularized problem faster than gradient descent]] are deterministic results about heavy ball on non-convex problems; this result is about NAG on an over-parameterized network in the linearization, a different setting.