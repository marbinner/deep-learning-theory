---
type: result
summary: For a homogeneous network with a twice-continuously-differentiable output, every limit point of the normalized parameters is the maximum-margin direction of a hard-margin support vector machine with the neural tangent kernel at that point.
rigor: proved
kind: corollary
provenance: published
source: "[[lyu2020gradient]]"
locator: "Corollary 4.5"
assumes: ["[[Homogeneous network training conditions]]", "[[Twice continuously differentiable network output]]", "[[No explicit regularization]]", "[[Gradient flow (definition)]]", "[[Gradient descent (definition)]]", "[[Small constant learning rate]]", "[[Infinite training time]]"]
independent-of: [data, target, initialization]
uses: ["[[Neural tangent kernel (definition)]]", "[[Maximum-margin classifier]]"]
about: ["[[Implicit bias of homogeneous networks]]"]
review: draft
---

Let $\Phi$ be a [[homogeneous network]] of order $L$ with a [[twice continuously differentiable network output]], trained on data $(x_i, y_i)$ by [[Gradient flow (definition)|gradient flow]] or by [[Gradient descent (definition)|gradient descent]] with a [[small constant learning rate]], under the [[homogeneous network training conditions]]; the source states the corollary for gradient flow under this smoothness condition as well. Then every limit point $\bar\theta$ of the normalized parameters $\{\theta_t / \lVert \theta_t \rVert : t \ge 0\}$ is along the maximum-margin direction of the hard-margin support vector machine with kernel

$$K(x, x') = \nabla_\theta \Phi(\bar\theta; x)^\top \nabla_\theta \Phi(\bar\theta; x') ,$$

the inner product of the gradients of the output with respect to the parameters, evaluated at $\bar\theta$. That is, for some $\alpha > 0$, $\alpha \bar\theta$ is the optimal solution of

$$\min_{\theta} \frac{1}{2} \lVert \theta \rVert^2 \quad \text{such that} \quad y_i \, \theta^\top \nabla_\theta \Phi(\bar\theta; x_i) \ge 1 \text{ for every } i .$$

The kernel is the [[neural tangent kernel (definition)|neural tangent kernel]] of the network frozen at the limit point $\bar\theta$. The source writes the kernel $K_{\bar\theta}$, with a subscript naming the point at which it is taken.

> [!notation]
> - $\alpha$ — the factor by which a limit point is scaled to become the optimal solution of the support vector machine problem.

```quote
Corollary 4.5 (Corollary of Theorem 4.4). Assume (S1). Then for gradient flow under assumptions (A2) - (A4) or gradient descent under assumptions (A2) - (A4), (S5), any limit point $\bar{{\bm{\theta}}}$ of $\{{\bm{\theta}}(t)/\|{\bm{\theta}}(t)\|_{2}:t\geq 0\}$ is along the max-margin direction for the hard-margin SVM with kernel $K_{\bar{{\bm{\theta}}}}({\bm{x}},{\bm{x}}^{\prime})=\left<\nabla\Phi_{{\bm{x}}}(\bar{{\bm{\theta}}}),\nabla\Phi_{{\bm{x}}^{\prime}}(\bar{{\bm{\theta}}})\right>$, where $\Phi_{{\bm{x}}}({\bm{\theta}}):=\Phi({\bm{\theta}};{\bm{x}})$. [...] That is, for some $\alpha>0$, $\alpha\bar{{\bm{\theta}}}$ is the optimal solution for the following constrained optimization problem:
```

## Proof

In the source, Corollary 4.5, which follows from its Theorem 4.4: at a KKT point of the maximum-margin problem, the gradient of the objective is a combination of the gradients of the active constraints, and those gradients are the parameter gradients of the output at the limit point.

## Remarks

- The corollary assumes the smoothness condition (S1) for both algorithms. For gradient flow the source also gives the version under the weaker condition (A1) alone, with the kernel built from a Clarke subgradient of the output at the limit point instead of a gradient.
- The support vector machine is linear in the features $\nabla_\theta \Phi(\bar\theta; x)$: the result says the network's own parameters, rescaled, solve a maximum-margin problem whose constraints are the parameter gradients of the output at the limit point.
- The kernel depends on the limit point, so the statement is about a support vector machine that is solved after the fact, at the point training reaches, and not about a kernel fixed before training.
- The statement is about any training set with labels in $\{-1, 1\}$ and any starting point from which training reaches the separation threshold. The training loss is the sum of the losses alone, so there is [[no explicit regularization]].
