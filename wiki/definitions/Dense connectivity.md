---
type: definition
kind: object
family: connection
summary: "Each layer takes the feature maps of all earlier layers as input, concatenated rather than summed, as in DenseNet."
axis: architecture
source: "[[huang2017densely]]"
locator: "Section 3, Eq. (2)"
topology: dense
streams: 1
mixing: fixed
constraint: "Only layers with the same feature-map size are connected."
review: draft
---

**Dense connectivity** is the connection pattern in which each layer takes the feature maps of all earlier layers as input, concatenated rather than summed, and passes its own feature maps to all later layers. With $h^{(l)}$ the feature maps that layer $l$ produces, $h^{(0)}$ the input, and $g_l$ the transformation of layer $l$,

$$h^{(l)} = g_l\bigl([h^{(0)}, h^{(1)}, \dots, h^{(l-1)}]\bigr),$$

where $[\,\cdot\,]$ is the concatenation of its arguments. In an $L$-layer network the connections number $L(L+1)/2$ instead of $L$, because each layer reads from all earlier layers and writes to all later ones. The paper takes $g_l$ to be batch normalization, a rectified linear unit and a convolution. If each layer produces $k$ feature maps — the growth rate — layer $l$ reads $k(l-1)$ of them from the layers before it, in addition to the channels of the input. Concatenation is not possible where the feature-map size changes, so the network is divided into dense blocks, with transition layers between them that convolve and pool to change the feature-map size.

```quote
To further improve the information flow between layers we propose a different connectivity pattern: we introduce direct connections from any layer to all subsequent layers. [...] Consequently, the $\ell^{th}$ layer receives the feature-maps of all preceding layers, $\mathbf{x}_{0},\dots,\mathbf{x}_{\ell-1}$, as input:
$$\vskip-4.30554pt\mathbf{x}_{\ell}=\ H_{\ell}([\mathbf{x}_{0},\mathbf{x}_{1},\ldots,\mathbf{x}_{\ell-1}]),$$
where $[\mathbf{x}_{0},\mathbf{x}_{1},\ldots,\mathbf{x}_{\ell-1}]$ refers to the concatenation of the feature-maps produced in layers $0,\dots,\ell-1$. Because of its dense connectivity we refer to this network architecture as Dense Convolutional Network (DenseNet).
```

> [!notation]
> - $h^{(l)}$ — the feature maps that layer $l$ produces; $h^{(0)}$ is the input image.
> - $g_l$ — the transformation applied by layer $l$.

## Remarks

- The source writes the feature maps of layer $\ell$ as `$\mathbf{x}_\ell$` and its transformation as `$H_\ell$`; here they are $h^{(l)}$ and $g_l$, since $H$ is the Hessian in this wiki.
- The difference from a [[Residual connection]] is the combination: a residual connection adds the input to the output of the block, while dense connectivity concatenates the outputs of all earlier layers.
- The paper's DenseNet-BC adds a bottleneck $1\times1$ convolution that produces $4k$ feature maps before the $3\times3$ convolution, and a compression factor $\theta$ that reduces the feature maps at each transition layer (Section 3).
