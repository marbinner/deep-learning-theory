---
type: definition
kind: object
family: initialization
summary: The initialization that draws each layer's weights from a zero-mean Gaussian with variance twice the inverse of the fan-in, and sets the biases to zero, for rectifier networks.
aliases: [Kaiming initialization]
axis: initialization
source: "[[he2015delving]]"
locator: "Section 2.2, Eq. (10)"
distribution: gaussian
variance-scaling: fan-in
depth-scaled: no
architectures: ["[[Convolutional networks]]"]
review: draft
---

**He initialization**, also called Kaiming initialization, draws every weight of a layer independently from a zero-mean Gaussian distribution whose variance is twice the inverse of the fan-in, and sets every bias to zero:

$$\operatorname{Var}\bigl(W^{(l)}\bigr) = \frac{2}{n_{\mathrm{in}}}, \qquad b^{(l)} = 0,$$

where $n_{\mathrm{in}}$ is the fan-in of layer $l$, the number of connections that each of its units has to the layer below. The factor two accounts for the rectifier: when the weights have a symmetric distribution around zero and the biases are zero, the preactivation is symmetric around zero, so the rectifier zeroes the negative half and the expected square of its output is one half the variance of the preactivation; the source derives the variance by asking that the product of the per-layer factors over the depth be one ([[he2015delving]], Section 2.2, Eq. (10)).

> [!notation]
> - $n_{\mathrm{in}}$ — the fan-in of a layer: the number of its inputs, the number of units of the layer below; in a convolutional layer, multiplied by the spatial size of the filter.
> - $n_{\mathrm{out}}$ — the fan-out of a layer: the number of its outputs, the number of its units; in a convolutional layer, multiplied by the spatial size of the filter.
> - $a$ — the initialized slope of the negative part of a parametric rectified linear unit.

```quote
This leads to a zero-mean Gaussian distribution whose standard deviation (std) is $\sqrt{2/{n_{l}}}$. This is our way of initialization. We also initialize $\mathbf{b}=0$.
```

## Remarks

- The source writes `n_l = k^2 c` for the number of connections of a response, where `k` is the spatial size of the filter and `c` the number of input channels, and `n̂_l = k^2 d` for the length of the reshaped gradient vector in the backward pass, with `d` the number of filters; this page writes the fan-in as $n_{\mathrm{in}}$ and keeps the two cases apart where it matters.
- The source derives a second condition from the backward pass, with the fan-out in place of the fan-in, so the variance is $2/n_{\mathrm{out}}$; it says that either condition suffices for both signals, because the ratio of the forward and backward products is a ratio of channel counts that is not small in the designs it uses (Section 2.2, Eqs. (13)-(14)).
- For a parametric rectifier with initialized coefficient `a` the variance is $2/((1+a^2)n_{\mathrm{in}})$, which is the rectifier's for `a = 0` and the variance of the linear case for `a = 1` (Section 2.2, Eq. (15)).
- The derivation is a variance argument under the assumptions that the weights are independent with zero mean and a symmetric distribution, that the biases are zero, and that the activations of a layer are mutually independent, share one distribution, and are independent of the weights; in the backward pass it also assumes that the derivative of the rectifier and the back-propagated gradient are independent of each other, and that the weights and the back-propagated gradient are independent. It is not a theorem. The wiki states the forward case as [[Rectifier initialization keeps the activation variance constant across layers]], and [[Rectifier initialization]] records the derivation.
- The source uses the same variance for the first layer although no rectifier is applied to the input, and says that the factor of one half on a single layer does not matter (Section 2.2).
