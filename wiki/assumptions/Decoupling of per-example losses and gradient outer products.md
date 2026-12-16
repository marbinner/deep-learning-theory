---
type: assumption
summary: "The per-example losses and the outer products of the model's gradients are uncorrelated, so their sample averages factor."
axis: [data, objective]
source: "[[mori2022power]]"
locator: "Section 3.1, Assumption 3.1"
review: draft
---

For the training examples, the per-example loss $\ell_i$ and the outer product $\nabla_\theta f(x_i;\theta)\nabla_\theta f(x_i;\theta)^\top$ of the model's gradient are uncorrelated, so the sample average of their products factors as

$$\frac{1}{n}\sum_{i=1}^{n}\ell_i\,\nabla_\theta f(x_i;\theta)\nabla_\theta f(x_i;\theta)^\top=\left(\frac{1}{n}\sum_{i=1}^{n}\ell_i\right)\left(\frac{1}{n}\sum_{i=1}^{n}\nabla_\theta f(x_i;\theta)\nabla_\theta f(x_i;\theta)^\top\right).$$

```quote
#### Assumption 3.1 (decoupling approximation) .

The quantities $\ell_{\mu}$ and

$$C_{f}^{(\mu)}(\theta):=\nabla f(\theta,x^{(\mu)})\nabla f(\theta,x^{(\mu)})^{\mathrm{T}}$$

are uncorrelated, which implies

$\displaystyle\frac{1}{N}\sum_{\mu=1}^{N}\ell_{\mu}C_{f}^{(\mu)}(\theta)=\left(\frac{1}{N}\sum_{\mu=1}^{N}\ell_{\mu}\right)\cdot\left(\frac{1}{N}\sum_{\mu=1}^{N}C_{f}^{(\mu)}\right)=L(\theta)\frac{1}{N}\sum_{\mu=1}^{N}C_{f}^{(\mu)}(\theta).$
```

## Remarks

- The source calls this the decoupling approximation and says it seems justified for large networks in which $\nabla f$ behaves as a random vector; it verifies the approximation experimentally along the training dynamics (Section 3.1 and Section 5.1).
- It is a joint condition on the data and the objective, because the average is over the training examples and the outer product is of the model's gradient on them.
