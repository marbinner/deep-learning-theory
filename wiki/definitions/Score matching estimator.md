---
type: definition
kind: procedure
axis: algorithm
summary: The estimator that minimizes the sample version of the score matching objective, which is a sample average of the trace of the model score's Jacobian and half its squared norm.
source: "[[song2020sliced]]"
locator: "Section 2.1, the unnumbered equation after Eq. (3), and Appendix B.4, Corollary 1"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let $\Theta$ be the parameter space. The **score matching estimator** is the parameter value that minimizes the sample version of the [[score matching objective]] over $\Theta$,

$$\hat\theta := \arg\min_{\theta\in\Theta} \tilde J(\theta), \qquad \tilde J(\theta) := \frac{1}{n}\sum_{i=1}^{n}\left[\operatorname{tr}\nabla_x r_\theta(x_i) + \frac{1}{2}\lVert r_\theta(x_i)\rVert^2\right],$$

where the constant of [[The score matching objective is computable from the model alone]] is dropped because it does not depend on $\theta$.

```quote
The constant can be ignored and the following unbiased estimator of the remaining terms is used to train $\tilde{p}_{m}(\mathbf{x};{\boldsymbol{\theta}})$:

$$\hat{J}({\boldsymbol{\theta}};\mathbf{x}_{1}^{N})\triangleq\frac{1}{N}\sum_{i=1}^{N}\bigg[\operatorname{tr}(\nabla_{\mathbf{x}}\mathbf{s}_{m}(\mathbf{x}_{i};{\boldsymbol{\theta}}))+\frac{1}{2}\left\lVert\mathbf{s}_{m}(\mathbf{x}_{i};{\boldsymbol{\theta}})\right\rVert_{2}^{2}\bigg],$$

[...] we can also conclude that the score matching estimator $\hat{{\boldsymbol{\theta}}}_{N}\triangleq\argmin_{{\boldsymbol{\theta}}\in\Theta}\hat{J}({\boldsymbol{\theta}};\mathbf{x})$ is consistent
```

> [!notation]
> - $\hat\theta$ — the score matching estimate of the parameters.
> - $\tilde J(\theta)$ — the sample version of the score matching objective.

## Remarks

- The source writes `N` for the number of observations and `Ĵ` for the sample objective; this note writes $n$ and $\tilde J$. The source's `s_m` is this note's $r_\theta$.
- The source's parameter space is `Θ`; this note writes it $\Theta$ without saying what it is. [[Compact parameter space with Lipschitz model scores]] adds the compactness that the consistency result assumes of it, and the definition itself needs none.
- The definition fixes the estimator as a minimizer and says nothing about how the minimizer is found. Whether an optimizer reaches it is a separate question, and [[The score matching estimator is consistent]] states the conditions under which it does not matter.
- The sample objective is the average of the quantity of [[The score matching objective is computable from the model alone]] over the training examples, and it is an unbiased estimate of the objective up to the constant.