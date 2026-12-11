---
type: assumption
summary: Each bias vector of the network has independent Gaussian entries, with a mean and a variance attached to that vector.
axis: initialization
source: "[[yang2019tensor]]"
locator: "Corollary 5.6"
review: draft
---

Each bias vector $b$ of the network has independent Gaussian entries, with a mean and a variance attached to that vector. In the tensor program of the network the bias is an input G-var, so its entries are sampled once and not computed from anything else.

```quote
each of its weights $W$ and biases $b$ are randomized as $W_{\alpha\beta}\sim\mathcal{N}(0,\sigma_{W}^{2}/n),b_{\alpha}\sim\mathcal{N}(\mu_{b},\sigma_{b}^{2})$ for a collection of sampling hyperparameters $\{\sigma_{W}\}_{W},\{\mu_{b},\sigma_{b}\}_{b}$
```

## Remarks

- The mean need not be zero, and the variance is attached to each bias vector rather than scaled by a width; the weights are the vectors whose variance the width scales, which [[Gaussian weight matrices with variance scaled by the width]] states.
- The source states this for a network of standard architecture, so the assumption is about the biases of such a network rather than about the inputs of an arbitrary tensor program.
