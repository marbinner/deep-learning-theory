---
type: definition
kind: procedure
family: normalization
summary: A layer that standardizes the summed inputs of a layer over its hidden units on each example separately, then rescales and shifts each unit with a learned gain and shift.
axis: architecture
source: "[[ba2016layer]]"
locator: "Section 3, Eq. (3)"
review: draft
---

**Layer normalization** is a layer that standardizes the summed inputs of a layer over its hidden units on each example separately, then rescales and shifts each unit with a gain and a shift learned with the rest of the network.

Let $a \in \mathbb{R}^m$ be the summed inputs of a layer on one example. Layer normalization computes

$$\mu = \frac{1}{m}\sum_{j=1}^{m} a_j, \qquad s = \sqrt{\frac{1}{m}\sum_{j=1}^{m}\left(a_j-\mu\right)^2},$$

$$h_j = \varphi\left(\gamma_j\,\frac{a_j-\mu}{s} + \beta_j\right),$$

where $\varphi$ is the activation function and $h$ is the output of the layer.

```quote
Notice that changes in the output of one layer will tend to cause highly correlated changes in the summed inputs to the next layer, especially with ReLU units whose outputs can change by a lot. This suggests the “covariate shift” problem can be reduced by fixing the mean and the variance of the summed inputs within each layer. We, thus, compute the layer normalization statistics over all the hidden units in the same layer as follows: [...] where $H$ denotes the number of hidden units in a layer. The difference between Eq. (2) and Eq. (3) is that under layer normalization, all the hidden units in a layer share the same normalization terms $\mu$ and $\sigma$, but different training cases have different normalization terms. Unlike batch normalization, layer normaliztion does not impose any constraint on the size of a mini-batch and it can be used in the pure online regime with batch size 1.
```

> [!notation]
> - $a$ — the summed input of a layer, before normalization.
> - $\mu$ — the mean of the summed inputs of a layer on one example.
> - $s$ — the standard deviation of the summed inputs of a layer on one example.
> - $\gamma_j$ — the gain of unit $j$ in the normalization, learned.
> - $\beta_j$ — the shift of unit $j$ in the normalization, learned.
> - $h$ — the output of the layer-normalized layer.

## Remarks

- The statistics are computed across the units of a layer, not across a mini-batch, so the layer behaves the same at training and at inference and can be applied with a batch of size one. In a recurrent network the statistics are computed separately at each time step, with one gain and one shift shared over time steps.
- The source writes the number of hidden units as `H`, which is the Hessian in this wiki, so the note writes the width $m$; it writes the gain as `g`, which the note writes $\gamma_j$ as in [[Batch normalization (definition)]]; and it writes the normalized input as $\sigma$, which the note writes $s$ because $\sigma$ is the standard deviation of the label noise in this wiki.
- The paper contrasts this with batch normalization, whose statistics depend on the other examples of the mini-batch ([[Batch normalization (definition)]]).
