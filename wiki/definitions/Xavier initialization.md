---
type: definition
kind: procedure
axis: initialization
summary: The initialization that sets the weight variance to the inverse of the fan-in in the forward pass, or of the fan-out in the backward pass, and which the source calls Xavier.
source: "[[he2015delving]]"
locator: "Section 2.2, Comparisons with Xavier Initialization"
review: draft
---

**Xavier initialization** is the scheme that [[he2015delving]] calls "Xavier", attributing it to Glorot and Bengio: the variance of the weights is chosen so that the variance of the activations is the same in every layer, which in the forward pass gives $n_{\mathrm{in}} \operatorname{Var}(W) = 1$, and so a weight variance of $1/n_{\mathrm{in}}$; the backward pass gives $n_{\mathrm{out}} \operatorname{Var}(W) = 1$ instead, and the source says that the original derivation adopts the variance for uniform distributions and averages the forward and backward cases ([[he2015delving]], Section 2.2). The source writes it as a zero-mean Gaussian with standard deviation $1/\sqrt{n_{\mathrm{in}}}$.

> [!notation]
> - $n_{\mathrm{in}}$ — the fan-in of a layer: the number of its inputs, the number of units of the layer below; in a convolutional layer, multiplied by the spatial size of the filter.
> - $n_{\mathrm{out}}$ — the fan-out of a layer: the number of its outputs, the number of its units; in a convolutional layer, multiplied by the spatial size of the filter.

```quote
The derivation in [7] only considers the linear case, and its result is given by $n_{l}\emph{Var}[w_{l}]=1$ (the forward case), which can be implemented as a zero-mean Gaussian distribution whose std is $\sqrt{1/{n_{l}}}$.
```

## Remarks

- The scheme is due to Glorot and Bengio (2010), whose paper the wiki holds no note of; this note records it as the source of this page describes it, and it is one of the two initializations that the source compares.
- The source adds a footnote to the sentence quoted above: in the original, the derived variance is used for uniform distributions, and the forward and backward cases are averaged. The source does not give the resulting variance, and the "Xavier" it compares with is the forward case alone, with standard deviation $1/\sqrt{n_{\mathrm{in}}}$.
- Its derivation assumes that the activations are linear, which the source says is invalid for a rectifier; that assumption is what the [[Rectifier initialization]] replaces with a factor of one half (Section 2.2).
