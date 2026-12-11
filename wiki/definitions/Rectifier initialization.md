---
type: definition
kind: procedure
axis: initialization
summary: The initialization that draws the weights of a rectifier layer from a zero-mean Gaussian whose variance is twice the inverse of the fan-in, so that the rectifier's zeroing of half of the inputs does not shrink the activations with depth.
source: "[[he2015delving]]"
locator: "Section 2.2, Eq. (10)"
architectures: ["[[Convolutional networks]]"]
review: draft
---

**Rectifier initialization** draws every weight of a layer independently from a zero-mean Gaussian with variance $2/n_{\mathrm{in}}$, where $n_{\mathrm{in}}$ is the fan-in of the layer, the number of connections that each of its units has to the layer below, and it sets every bias to zero ([[he2015delving]], Section 2.2, Eq. (10)); the source gives the scheme no name, calling it only "our way of initialization". It is the scheme that later work calls He initialization: [[maennel2020what]] initializes its parameters with the "He normal algorithm", citing this paper for it ([[maennel2020what]], Appendix A.3). For a convolutional layer the fan-in is the spatial size of the filter squared times the number of input channels, which the source writes `n_l = k^2 c`.

> [!notation]
> - $n_{\mathrm{in}}$ — the fan-in of a layer: the number of its inputs, the number of units of the layer below; in a convolutional layer, multiplied by the spatial size of the filter.
> - $a$ — the initialized slope of the negative part of a parametric rectified linear unit.

```quote
This leads to a zero-mean Gaussian distribution whose standard deviation (std) is $\sqrt{2/{n_{l}}}$. This is our way of initialization. We also initialize $\mathbf{b}=0$.
```

## Remarks

- The source writes `n_l = k^2 c` for the number of connections of a response, where `k` is the spatial size of the filter and `c` the number of input channels, and `n̂_l = k^2 d` for the number of connections of a filter in the backward pass, with `d` the number of filters; this page writes both as $n_{\mathrm{in}}$ and keeps the two apart where it matters.
- The source derives the same condition from the backward pass, Eq. (14), with the fan-out in place of the fan-in, so the variance is $2/n_{\mathrm{out}}$; it says that either condition suffices, because the ratio of the forward and backward products is a ratio of channel counts that is not small in the designs it uses (Section 2.2).
- For a parametric rectified linear unit ([[PReLU]]) with initialized coefficient `a` the variance is $2/((1+a^2) n_{\mathrm{in}})$, which is the rectifier's for `a = 0` and the variance of the linear case for `a = 1` (Section 2.2, Eq. (15)).
- The scheme that the source compares it with, which it calls "Xavier" and attributes to Glorot and Bengio, has the variance $1/n_{\mathrm{in}}$ in the forward case, which the source notes is not small enough to stall the models it uses at up to 22 layers but is at 30 (Section 2.2).
