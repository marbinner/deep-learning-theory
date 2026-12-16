---
type: result
summary: Applying gradient descent after a symmetric positive-definite linear change of variables gives gradient descent preconditioned by the square of the change-of-variables matrix.
rigor: proved
kind: proposition
provenance: published
source: "[[bottou2018optimization]]"
locator: "Section 6, Equations (6.1)–(6.2)"
assumes: ["[[The training objective is continuously differentiable]]", "[[Gradient descent (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
uses: ["[[Preconditioned stochastic gradient descent]]"]
about: ["[[Second-order and natural gradient methods]]"]
review: draft
---

Let the training objective $\mathcal{L}$ be continuously differentiable, let $P$ be a symmetric positive-definite matrix, and let the transformed parameters be $\tilde\theta = P^{-1}\theta$, so that the objective in the transformed coordinates is

$$\tilde{\mathcal{L}}(\tilde\theta) = \mathcal{L}(P\tilde\theta) .$$

Run [[Gradient descent (definition)|gradient descent]] on $\tilde{\mathcal{L}}$ with step size $\eta$,

$$\tilde\theta_{t+1} = \tilde\theta_t - \eta \, \nabla_{\tilde\theta} \tilde{\mathcal{L}}(\tilde\theta_t) .$$

Then the parameters $\theta_t = P \tilde\theta_t$ obey

$$\theta_{t+1} = \theta_t - \eta \, P^2 \nabla_\theta \mathcal{L}(\theta_t) ,$$

which is [[Preconditioned stochastic gradient descent]] with preconditioning matrix $\Phi = \eta P^2$.

```quote
The full gradient iteration for this problem has the form

$$\tilde{w}_{k+1}\leftarrow\tilde{w}_{k}-\alpha_{k}B\nabla F(B\tilde{w}_{k}),$$

which, after scaling by $B$ and defining $\{w_{k}\}:=\{B\tilde{w}_{k}\}$, corresponds to the iteration

$$w_{k+1}\leftarrow w_{k}-\alpha_{k}B^{2}\nabla F(w_{k}).$$

(6.2)
```

> [!notation]
> - $P$ — the symmetric positive-definite matrix of the linear change of variables, written `B` in the source.
> - $\tilde\theta$ — the parameters in the transformed coordinates of the objective $\tilde{\mathcal{L}}$.

## Proof

The objective in the transformed coordinates has gradient $\nabla_{\tilde\theta}\tilde{\mathcal{L}}(\tilde\theta) = P^\top \nabla_\theta \mathcal{L}(P\tilde\theta) = P\nabla_\theta \mathcal{L}(\theta)$ because $P$ is symmetric. Substituting the gradient descent step gives $\tilde\theta_{t+1} = \tilde\theta_t - \eta P \nabla_\theta \mathcal{L}(\theta_t)$, and multiplying by $P$ gives the preconditioned step with $\Phi = \eta P^2$.

## Remarks

- The source derives the form by applying gradient descent to the reparameterized objective and rescaling the iterates; it writes the objective `F`, the parameters `w`, the step size `\alpha` and the change-of-variables matrix `B`. The wiki's `B` is the batch size, so this note writes the matrix $P$ and the transformed parameters $\tilde\theta$.
- The statement is an identity about a change of variables and a gradient step, not a convergence claim: the curvature of the transformed problem, and hence the step size that is stable or optimal for it, is that of the transformed Hessian $P H P$, whose condition number is the condition number of the original Hessian measured in the metric of the transformation.
- With $P = H^{-1/2}$ on a strongly convex quadratic, the preconditioned step is the Newton step; [[Newton's method reaches the minimizer of a positive-definite quadratic in one step]] records that one such step reaches the minimizer.
