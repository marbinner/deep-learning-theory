---
type: assumption
summary: Every filter of every convolutional layer has independent standard normal entries, and each layer scales its activated output by the convolutional analogue of the factor that keeps the activation norm approximately at initialization.
axis: initialization
source: "[[arora2019exact]]"
locator: "Section 3; Section 4"
architectures: ["[[Convolutional networks]]"]
review: draft
---

A convolutional network of depth $L$ has filters $W^{(l)}$ of size $q \times q$ for every pair of an input channel and an output channel, and every entry of every filter is drawn independently from the standard normal distribution $\mathcal{N}(0, 1)$ at initialization. The filter produces the pre-activation, the activation is applied to it, and the activated output is multiplied by

$$\sqrt{\frac{\nu}{C^{(l)} q^2}}$$

where $C^{(l)}$ is the number of output channels of the layer, $q^2$ is the number of positions in a filter, and $\nu$ is the reciprocal of the second moment of the activation at a standard normal input. The factor is the convolutional analogue of the one that the source shows keeps the norm of the activations approximately at initialization in the fully connected network (Section 3); for the rectified linear unit $\nu = 2$.

```quote
For $h=1,\ldots,L$, $\beta=1,\ldots,{C}^{(h)}$, the intermediate outputs are defined as $\displaystyle\tilde{\bm{x}}_{(\beta)}^{(h)}=\sum_{\alpha=1}^{{C}^{(h-1)}}\bm{W}_{(\alpha),(\beta)}^{(h)}*\bm{x}_{(\alpha)}^{(h-1)},\quad\bm{x}^{(h)}_{(\beta)}=\sqrt{\frac{c_{\sigma}}{{C}^{(h)}\times q\times q}}\sigma\left(\tilde{\bm{x}}_{(\beta)}^{(h)}\right),$ where each $\bm{W}_{(\alpha),(\beta)}^{(h)}\in\mathbb{R}^{q\times q}$ is a filter with standard Gaussian initialization.
```

> [!notation]
> - $C^{(l)}$ — the number of channels of layer $l$; $C^{(0)}$ is the number of channels of the input image.
> - $q$ — the side of the square window that one filter reads.
> - $\nu$ — the reciprocal of the second moment of the activation at a standard normal input.

## Remarks

- The scaling is the convolutional counterpart of the $1/\sqrt{m_{l-1}}$ scaling of [[Gaussian initialization of a fully connected network]], which the source shows keeps the norm of the activations approximately at initialization in the fully connected network. The source writes the number of channels of a layer as `C^{(h)}` and the filter size as `q`; this note translates the layer index to $l$ and keeps `q`.
- The source uses the same initialization for the fully connected readout, whose weight matrix has independent standard normal entries.
- [[NTK parameterization]] states the same kind of initialization for a fully connected network, with the variance of a bias left free; this note is about the filters of a convolutional network and has no bias term, as the source's architecture has none.
