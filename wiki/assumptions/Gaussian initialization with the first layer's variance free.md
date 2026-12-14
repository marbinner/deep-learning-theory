---
type: assumption
summary: Weights and biases are independent centred Gaussians, the weight variance of each hidden layer is a fixed constant over the width of the layer below it, and the variance of the first layer is left free.
axis: [architecture, initialization]
source: "[[matthews2018gaussian]]"
locator: "Section 2.1, Equations (4) to (6)"
architectures: ["[[Multilayer perceptron]]"]
implies: ["[[Gaussian initialization of a fully connected network]]"]
review: draft
---

A fully connected network has i.i.d. Gaussian weights and biases,

$$W^{(l)}_{ij} \sim \mathcal{N}(0, C_{\mathrm{w}}^{(l)}), \qquad b^{(l)}_i \sim \mathcal{N}(0, C_{\mathrm{b}}^{(l)}),$$

with the weight variance of each layer from the second on scaled by the width of the layer below it,

$$C_{\mathrm{w}}^{(l)} = \frac{\hat{C}_{\mathrm{w}}^{(l)}}{m_{l-1}} \qquad \text{for } l \ge 2,$$

with $\hat{C}_{\mathrm{w}}^{(l)}$ held fixed as the widths grow. The variance $C_{\mathrm{w}}^{(1)}$ of the first layer is not scaled and is left free, and no condition is placed on the bias variances $C_{\mathrm{b}}^{(l)}$.

```quote
In particular we will assume independent normal distributions on the weights and biases

$\displaystyle{w}^{(\mu)}_{i,j}{}$
$\displaystyle\sim\mathcal{N}(0,C_{w}^{(\mu)})\hskip 5.0pt\text{i.i.d.}$

(4)

$\displaystyle{b}^{(\mu)}_{i}{}$
$\displaystyle\sim\mathcal{N}(0,C_{b}^{(\mu)})\hskip 5.0pt\text{i.i.d.}.$

(5)

[...] The weight variances for $\mu\geq 2$ will be scaled according to the width of the network to avoid a divergence in the variance of the activities in this limit. As will become apparent, the appropriate scaling is

$\displaystyle C_{w}^{(\mu)}=\frac{\hat{C}_{w}^{(\mu)}}{0pt_{\mu-1}}\,,\hskip 12.0pt\mu\geq 2\,.$

(6)

The assumption is that $\hat{C}_{w}^{(\mu)}$ will remain fixed as we take the limit.
```

> [!notation]
> - $C_{\mathrm{w}}$ — the variance of the weights of a layer, with the superscript $(l)$ naming the layer.
> - $C_{\mathrm{b}}$ — the variance of the biases of a layer, with the superscript $(l)$ naming the layer.
> - $\hat{C}_{\mathrm{w}}$ — the weight variance of a layer before it is divided by the width of the layer below; it stays fixed as the widths grow, with the superscript $(l)$ naming the layer.

## Remarks

- Only the layers from the second on are scaled. The first layer's variance $C_{\mathrm{w}}^{(1)}$ is left free, so nothing in the condition ties it to the input dimension $d$; the source's proof reparameterises the weights of each layer as standard normals times the square root of that layer's weight variance (Equation (21), Section 6), which is Equation (4) with the first layer's variance kept as it is.
- This is weaker at the first layer than [[Gaussian initialization of a fully connected network]], which sets every layer's weight variance to $\sigma_w^2/m_{l-1}$, the first included, and so fixes $C_{\mathrm{w}}^{(1)} = \sigma_w^2/d$. The two agree on the layers from the second on, where both scale the variance by the width of the layer below.
- The source calls the scaling the one Neal (1996) analysed for a single hidden layer, where the values of the output of the second layer converge to a multi-output Gaussian process if the activities have bounded variance (Section 2.1).
- The source writes the layer index as `mu` and the widths as `n_mu`; here they are $l$ and $m_{l-1}$, since $m$ is the width throughout the wiki and $n$ is the number of training examples. The arXiv text prints the width symbol as `0pt`.
- The source writes the standard normals of its proof with the letter the wiki writes `\varepsilon`; the condition itself is Equations (4) to (6), which fix the weights and biases as Gaussian with the variances above and name no such letter.
