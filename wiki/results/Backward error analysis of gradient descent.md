---
type: result
summary: One step of gradient descent with step size $\eta$ lies, to higher order in $\eta$, on the flow of the modified objective $\mathcal{L} + \frac{\eta}{4}\lVert\nabla\mathcal{L}\rVert^2$, which penalizes the squared gradient norm.
rigor: proved
kind: theorem
provenance: published
source: "[[barrett2021implicit]]"
locator: "Theorem 3.1"
assumes: ["[[Gradient descent (definition)]]", "[[Gradient flow (definition)]]", "[[Sufficiently differentiable loss]]"]
independent-of: [data, target, architecture, regime]
about: ["[[Implicit gradient regularization]]"]
review: draft
---

Let $\mathcal{L}$ be the training objective, assumed sufficiently differentiable on the parameter space, and run [[Gradient descent (definition)|gradient descent]]

$$\theta_{t} = \theta_{t-1} - \eta \nabla_\theta \mathcal{L}(\theta_{t-1})$$

with step size $\eta$. The [[Gradient flow (definition)|gradient flow]] of the modified objective

$$\tilde{\mathcal{L}}(\theta) = \mathcal{L}(\theta) + \frac{\eta}{4} \lVert \nabla_\theta \mathcal{L}(\theta) \rVert^2$$

approximates the steps of gradient descent to higher order: the local error $\lVert \theta_t - \tilde\theta(\eta) \rVert$ between one step of gradient descent and the solution $\tilde\theta$ of the modified flow started at $\theta_{t-1}$ is $O(\eta^3)$, while the same error for the flow of the original objective is $O(\eta^2)$. The source states the result for a loss it writes `E` on parameters in $\mathbb{R}^m$ and a step size it writes `h`, with the modified loss `E + lambda R_IG`, where `lambda = hm/4` and `R_IG` is the mean squared gradient; the form above is the same with `m` divided out.

> [!notation]
> - $\tilde{\mathcal{L}}$ — the modified objective: the training objective plus the penalty of its own gradient norm, as [[Backward error analysis of gradient descent]] derives it.

```quote
Let $E$ be a sufficiently differentiable function on a parameter space $\theta\in\mathbb{R}^{m}$. The modified equation for gradient flow (Equation 5) is of the form [...] where $\widetilde{E}=E+\lambda R_{IG}$ is the modified loss introduced in Equation 2. [...] Now the local error $\|\theta_{n}-\tilde{\theta}(h)\|$ between $\tilde{\theta}(h)$ and one step of gradient descent $\theta_{n}=\theta_{n-1}-h\nabla E(\theta_{n-1})$ is of order $\mathcal{O}(h^{3})$, while it is of order $\mathcal{O}(h^{2})$ for gradient flow with the original loss.
```

## Proof

The source proves it by backward error analysis of the explicit Euler method: it computes the first-order correction of the modified vector field, shows that for a gradient vector field it is the gradient of minus one quarter of the squared gradient norm, and checks the orders of the local error (Theorem 3.1 and its proof, with Appendix A.1 of the source).

## Remarks

- The theorem says that the discrete steps of gradient descent follow a modified dynamics better than the original one; it is a statement about the algorithm's trajectory, not about the value of the loss at a minimum. The two objectives share their minima and their zeros for a non-negative objective ([[The modified loss and the original loss share their minima]]).
- The approximation holds below a bound on the step size that the source does not compute: Remark 3.2 of the source names the moderate learning rate regime, below `h_0 = CR/M` where the gradient of the loss is analytic and bounded by `M` on a ball of radius `R` around the initialization, and writes that computing `h_0` in general is beyond its scope.
- The source derives the result for full-batch gradient descent and leaves the extension to stochastic gradient descent beyond the scope of the paper; its experiments with SGD are numerical consistency, not a theorem.
- The source writes the step size as `h` and the loss as `E`; this wiki writes the step size $\eta$ and the objective $\mathcal{L}$, and the penalty as $\tilde{\mathcal{L}} - \mathcal{L}$.