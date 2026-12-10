---
type: assumption
axis: data
summary: The entries of the input of every layer are independent of each other and share a distribution, and the input of every layer is independent of that layer's weights.
source: "[[he2015delving]]"
locator: "Section 2.2"
review: draft
---

The entries of the input of every layer are independent of each other and share a distribution, and that input is independent of the weights of the layer: for the first layer the input of the network, and for the others the activation of the layer below. The condition fixes neither the mean nor the variance of an entry: the source notes that the expected square of an entry and its variance differ when its mean is not zero, and that the activation of a rectifier layer does not have mean zero.

```quote
As in [7], we assume that the elements in $\mathbf{x}_{l}$ are also mutually independent and share the same distribution, and $\mathbf{x}_{l}$ and $\mathrm{W}_{l}$ are independent of each other.
```

## Remarks

- For the first layer the input is the data, and for the others it is the activation of the layer below, so the condition covers the data and the network's activations together; the weights themselves are [[Independent weights with a common variance per layer|independent with a common variance]].
- It is what makes the expected square of a preactivation the sum of the expected squares of its terms, which is the first step of the variance recursion of [[Rectifier initialization keeps the activation variance constant across layers]].
- The source's derivation needs the entries to have a finite second moment, which the condition leaves implicit.
