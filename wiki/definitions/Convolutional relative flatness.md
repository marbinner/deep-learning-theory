---
type: definition
kind: quantity
summary: A convolutional specialization of relative flatness for networks with global average pooling, weighting filter inner products by softmax uncertainty and average patch geometry.
source: "[[taleghani2026accurate]]"
locator: "Definition 1"
about: ["[[Flat minima]]"]
review: draft
---

For a convolutional classifier with global average pooling, let $\mathcal{K}$ collect the final convolutional filters $u_c$, one per output class $c$, let $\hat y_c^{(i)}$ be the softmax probability of class $c$ for sample $i$, and let $\bar z^{(i,r)}$ be the average of the vectorized patches extracted from input channel $r$ of sample $i$. The **convolutional relative flatness** is

$$\kappa = \frac{1}{B} \sum_{i=1}^{B} \sum_{c=1}^{C_{\mathrm{out}}} \lVert u_c \rVert_2^2 \, \hat y_c^{(i)}\bigl(1 - \hat y_c^{(i)}\bigr) \sum_{r=1}^{C_{\mathrm{in}}} \lVert \bar z^{(i,r)} \rVert_2^2.$$

> [!notation]
> - $\mathcal{K}$ — the collection of final convolutional filters.
> - $u_c$ — the vectorized convolutional filter for output class $c$.
> - $C_{\mathrm{out}}$ — the number of output classes.
> - $C_{\mathrm{in}}$ — the number of input channels.
> - $\hat y_c^{(i)}$ — the softmax probability of class $c$ for sample $i$.
> - $\bar z^{(i,r)}$ — the average of the vectorized patches extracted from input channel $r$ of sample $i$; the source writes it `\bar{\phi}^{(b,s)}`.
> - $c$ — an output class index.
> - $r$ — an input channel index.
> - $s$ — the input channel index in the source's notation; this note writes it $r$.
> - $\kappa$ — the convolutional relative flatness.

```quote
#### Definition 1 (Convolutional Flatness under GAP) .

Let $\bar{\phi}^{(b,s)}\in\mathbb{R}^{K_{H}K_{W}}$ denote the average of all patches extracted from input channel $s$ of sample $b$. The flatness measure is define as:

$\displaystyle\kappa(K)=\frac{1}{B}\sum_{b=1}^{B}\left(\sum_{t=1}^{C_{\text{out}}}\langle k_{t},k_{t}\rangle\cdot\hat{y}^{(b)}_{t,s}\left(1-\hat{y}^{(b)}_{t,s}\right)\sum_{s=1}^{C_{\text{in}}}\left\|\bar{\phi}^{(b,s)}\right\|^{2}\right),$

(17)
```

## Remarks

- The source derives this expression from the exact Hessian trace of the cross-entropy loss with respect to the final convolutional filters when the network ends in global average pooling (Theorem 1).
- The source writes the softmax probability in Definition 1 as $\hat y^{(b)}_{t,s}$, with a channel subscript $s$, and its list of symbols describes it as the probability of class $t$ for batch $b$ and channel $s$. After global average pooling the logits have one entry per class, so the probability is per sample and class; this note drops the channel subscript and treats the source's channel subscript as a typographical error.
- The measure is a convolutional version of relative flatness, and the source argues that it is invariant to neuron-wise reparameterization of the kernels (Section 4).
