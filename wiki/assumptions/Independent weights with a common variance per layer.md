---
type: assumption
axis: initialization
summary: The weights of a layer are independent of each other and of its inputs, with zero mean and one common variance per layer.
source: "[[he2015delving]]"
locator: "Section 2.2"
review: draft
---

The weights of every layer are drawn independently of each other and of the inputs of that layer, from a distribution with zero mean and with one variance that is shared by every weight of the layer. The variance may differ from one layer to the next, and a layer whose weights are uniform on a symmetric interval meets the condition, as does a layer whose weights are Gaussian.

```quote
We let the initialized elements in $\mathrm{W}_{l}$ be mutually independent and share the same distribution. As in [7], we assume that the elements in $\mathbf{x}_{l}$ are also mutually independent and share the same distribution, and $\mathbf{x}_{l}$ and $\mathrm{W}_{l}$ are independent of each other.
```

## Remarks

- The condition is what makes the variance of a preactivation the sum of the variances of its terms, and so a product of per-layer factors. It says nothing about the value of the common variance, which is what an initialization scheme chooses.
- It does not require the weights to be Gaussian, and the derivation that uses it here needs no more than the mean and the variance.
- The source states it for a convolutional layer and applies it to the weights of a filter; the same sentence covers a fully connected layer with the number of connections of a unit in place of the filter's.
