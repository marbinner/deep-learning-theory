---
type: assumption
summary: The loss is the negative log-density of an exponential family whose natural parameter is the network output.
axis: objective
source: "[[martens2020natural]]"
locator: "Section 9.2, Equation (8)"
review: draft
---

The model's predictive distribution of the label given the network output is an exponential family whose natural parameter is that output, and the training loss is the negative logarithm of that density. An exponential family in natural parameters is a family of densities whose logarithm is linear in a statistic of the label plus a term that depends only on the parameter; the source writes the density in that form in the passage below.

```quote
While this condition may seem arbitrary, it is actually very natural and holds in the important case where $R_{y|z}$ corresponds to an exponential family model with “natural” parameters given by $z$. Stated in terms of equations this condition is

$\displaystyle\log r(y|z)=z^{\top}T(y)-\log Z(z)$

for some function $T(y)$, where $Z(z)$ is the normalizing constant/partition function. In this case we have $H_{\log r(y|z)}=-H_{\log Z}$ (which doesn’t depend on $y$), and so eqn. 8 holds trivially.
```

## Remarks

- The condition is on the loss, because the loss is the negative log-density. It covers the squared loss, whose predictive distribution is a normal with the network output as its mean, and the cross-entropy loss, whose predictive distribution is a multinomial whose natural parameter is the output and whose vector of class probabilities is the softmax of the output ([[martens2020natural]], Section 9.2).
- The source notes that the Gauss-Newton matrix depends on where the loss and the network are separated, while the Fisher does not; the condition is stated for the loss that contains the output non-linearity (Section 9.2).
