---
type: definition
kind: quantity
summary: The influence function estimate of leave-one-out influence, one over the sample size times the test gradient applied to the inverse Hessian and the training gradient.
source: "[[hammoudeh2024training]]"
locator: "Section 5.1.1, Equation (33)"
review: draft
---

For a training example $z_i$, a test example $z_{\mathrm{te}}$, and the empirical risk minimizer $\hat\theta$, the **influence function estimate of the leave-one-out influence** is

$$\hat{\mathcal{J}}(z_i; z_{\mathrm{te}}) := \frac{1}{n}\,\nabla_\theta \ell\bigl(f(x_{\mathrm{te}};\hat\theta), y_{\mathrm{te}}\bigr)^\top H_{\hat\theta}^{-1}\,\nabla_\theta \ell\bigl(f(x_i;\hat\theta), y_i\bigr),$$

where $H_{\hat\theta}$ is the Hessian of the training objective at $\hat\theta$. It is the [[pointwise training data influence]] of $z_i$ on $z_{\mathrm{te}}$ as estimated by the [[influence of a training example on the parameters|parameter influence]]: the derivative of the test loss with respect to upweighting $z_i$ is the test gradient applied to the parameter influence of $z_i$, and removing $z_i$ is the case $\varepsilon = -1/n$, so the change in the test loss is minus one over $n$ times that derivative.

```quote
Removing training instance $z_{i}$ from $\mathcal{D}$ is equivalent to ${\epsilon_{i}=-\frac{1}{n}}$ making the pointwise influence functions estimator

$${\widehat{\mathcal{I}}_{\textsc{IF}}\left(z_{i}\mathchar 59\relax z_{\text{te}}\right)}\coloneqq\frac{1}{n}\nabla_{\theta}{\mathcal{L}(z_{\text{te}};\theta^{(T)})}^{\intercal}{(H_{\theta}^{(T)})^{-1}}\nabla_{\theta}{\mathcal{L}(z_{i};\theta^{(T)})}\text{.}$$

(33)

More intuitively, Eq. (33) is the influence functions’ estimate of the leave-one-out influence of $z_{i}$ on $z_{\text{te}}$.
```

> [!notation]
> - $x_{\mathrm{te}}$ — the input of the test example.
> - $y_{\mathrm{te}}$ — the label of the test example.

## Remarks

- The source writes the parameters at the end of training as `\theta^{(T)}` and the loss of an example as `\mathcal{L}(z;\theta)`; this wiki writes $\hat\theta$ for the minimizer and the loss as $\ell(f(x;\theta), y)$.
- The source's sign makes a positive value mean that the training example lowers the test loss, which is the convention of [[Pointwise training data influence]]; the derivative of the test loss with respect to upweighting the example is minus $n$ times this estimate.
- The estimate needs one inverse-Hessian vector product per test example and one inner product per training example; the source reviews the stochastic implementation of the first and its cost (Section 5.1.1.1).