---
type: definition
kind: object
family: initialization
summary: "The initialization that draws each weight from a zero-mean distribution with variance one over the fan-in, so that a unit's weighted sum of unit-variance inputs has variance one."
axis: initialization
source: "[[LeCun et al. 1998]]"
locator: "Section 4.6, Eq. (16)"
distribution:
variance-scaling: fan-in
depth-scaled: no
review: draft
---

**LeCun initialization** draws each entry of the weight matrix $W^{(l)}$ of layer $l$ from a distribution with mean zero and variance

$$\operatorname{Var}\bigl(W^{(l)}\bigr) = \frac{1}{m_{l-1}},$$

where $m_{l-1}$ is the fan-in of the layer: the number of connections feeding into each of its units. The source chooses this variance so that a unit whose inputs are uncorrelated with variance one has a weighted sum of variance one, and gives the standard deviation as $1/\sqrt{m_{l-1}}$ ([[LeCun et al. 1998]], Section 4.6, Eqs. (14) to (16)). It fixes the mean and the standard deviation and names the uniform distribution as an example, without fixing the shape of the distribution.

```quote
Initializing Weights Assuming that: 1. the training set has been normalized, and 2. the sigmoid from Figure 4b has been used then weights should be randomly drawn from a distribution (e.g. uniform) with mean zero and standard deviation $\sigma_w = m^{-1/2}$ (16) where $m$ is the fan-in (the number of connections feeding into the node).
```

## Remarks

- The source's `m` is the fan-in, the number of connections feeding into the node; the wiki writes the fan-in of layer $l$ as $m_{l-1}$, since layer $l$ has $m_l$ units and $m_0 = d$.
- The source derives the standard deviation from the requirement that the outputs of each node have standard deviation about one, under the assumptions that the training set has been normalized and that its recommended sigmoid is used (Section 4.6). It is a variance calculation at initialization, not a theorem about a trained network.
- The source fixes the mean and the standard deviation of the weights and gives the uniform distribution as an example; it does not fix the shape of their distribution, so the note records no `distribution`.
- [[zhu2022robustness]] uses the same variance in its Section 5.1, with Gaussian weights of variance one over the fan-in, and its Table 1 gives the standard deviations of the same scheme.
