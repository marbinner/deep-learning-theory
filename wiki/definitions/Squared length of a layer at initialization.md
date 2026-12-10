---
type: definition
kind: quantity
summary: The average squared preactivation of a layer of a random network at initialization, and the recursion by which it is computed from the layer below.
source: "[[poole2016exponential]]"
locator: "Section 2, eqs. (2) and (3)"
review: draft
---

The **squared length** $q^{(l)}$ of layer $l$ of a network at initialization is the average over the $m_l$ units of the layer of the squared preactivation,

$$q^{(l)} = \frac{1}{m_l} \sum_{j=1}^{m_l} \bigl(z^{(l)}_j\bigr)^2 ,$$

where $z^{(l)}_j$ is the preactivation of unit $j$ of layer $l$, as in [[Gaussian initialization of a fully connected network]]. Under that initialization the width-averaged quantity is, for large $m_l$, given by the *length map*

$$q^{(l)} = \sigma_w^2 \, \mathbb{E}_\zeta\Bigl[\varphi\bigl(\sqrt{q^{(l-1)}}\, \zeta\bigr)^2\Bigr] + \sigma_b^2 ,$$

starting from $q^{(1)} = \sigma_w^2 q^{(0)} + \sigma_b^2$, where $q^{(0)}$ is the squared length of the input.

```quote
For example, consider the simplest case of a single input vector $\mathbf{x}^{0}$. As it propagates through the network, its length in downstream layers will change. We track this changing length by computing the normalized squared length of the input vector at each layer: [...] The function $\mathcal{V}$ in (3) is an iterative variance, or length, map that predicts how the length of an input in (2) changes as it propagates through the network.
```

> [!notation]
> - $q^{(l)}$ — the squared length of layer $l$: the average squared preactivation of its units.
> - $\zeta$ — a standard normal variable, over which the expectation is taken.

## Remarks

- [[poole2016exponential]] write the width of layer $l$ as `N_l` and the normalized squared length as `q^l`; the map itself is their `\mathcal{V}`. The wiki uses $m_l$ for the width and keeps $q^{(l)}$ for the quantity.
- The average is over the units of one layer of one random network. Because the preactivations of a wide layer are, to the approximation of the mean-field theory, independent Gaussian variables of that variance, the average equals the variance of the Gaussian, and the recursion follows.
- The definition says nothing about a network that has been trained; $q^{(l)}$ is computed with the weights as they are drawn at initialization.
