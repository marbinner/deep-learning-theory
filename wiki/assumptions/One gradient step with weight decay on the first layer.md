---
type: assumption
aliases: [One step with weight decay]
summary: The first layer takes one full-batch gradient step of the empirical loss with weight decay, the output weights frozen, with a step size that grows as a power of the width.
axis: algorithm
source: "[[young2026onestep]]"
locator: "Section 2.1"
models: ["[[Two-layer network]]"]
review: draft
---

The first-layer weights of a [[Two-layer network (definition)|two-layer network]] take one full-batch gradient step of the empirical risk with weight decay, from the initialization and with the output weights frozen:

$$W_1 = \rho W_0 + \eta G, \qquad \rho = 1 - \eta \lambda,$$

where $W_0$ is the initial first-layer weight matrix, $G$ the negative gradient of the empirical risk at $W_0$ on the training sample, $\eta$ the step size and $\lambda$ the weight decay. The step size grows with the width, $\eta \asymp m^{\delta}$ for an exponent $\delta$, and the decay is bounded so that $|\rho| = O(1)$. No second step is taken and no readout is fitted in this step.

> [!notation]
> - $\delta$ — the step-size exponent: the step size is $\eta \asymp m^{\delta}$.

```quote
We take one gradient step with step size $\eta\asymp m^{\delta}$ and weight decay $\lambda_{\mathrm{wd}}$, which gives the updated weights $$W_{1}=\rho W_{0}+\eta G,\qquad\rho=1-\eta\lambda_{\mathrm{wd}},\qquad\eta\asymp m^{\delta}.$$
```

> [!notation]
> - $W_1$ — the first-layer weights after the one gradient step; $W_0$ at initialization.
> - $G$ — the negative gradient of the empirical risk at initialization.
> - $\rho$ — the shrinkage factor of the weight decay: $\rho = 1 - \eta \lambda$, with $|\rho| = O(1)$.

## Remarks

- The step is the one of [[young2026onestep]], equation (2): the loss and the labels enter only through the gradient, so no target model is assumed.
- [[Two-step training one step on the first layer then the output layer]] is a different algorithm: it takes one step on a disjoint half of the samples and then fits the output layer by ridge regression on the other half. The step of this note trains nothing else, and the features it forms are evaluated on a second, independent copy of the inputs.
- The source writes the step size exponent as `δ` and the weight decay as `λ_wd`; this wiki writes $\delta$ and keeps the wiki's $\lambda$ for the weight decay, as the source's meaning is the same.