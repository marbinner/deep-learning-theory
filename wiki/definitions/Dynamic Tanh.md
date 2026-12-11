---
type: definition
kind: object
family: normalization
summary: "An elementwise replacement for normalization layers in transformers: a learned scaled hyperbolic tangent followed by a learned per-channel gain and shift."
axis: architecture
source: "[[zhu2025transformers]]"
locator: "Section 4, Eq. (2)"
built-from: "[[Hyperbolic tangent]]"
normalizes-over:
centres: no
learned-scale: yes
learned-shift: yes
batch-statistics: no
review: draft
---

**Dynamic Tanh** (DyT) is an elementwise layer that replaces a normalization layer in a transformer: for each token it applies a hyperbolic tangent to the activation scaled by one learned scalar, then multiplies by a learned per-channel gain and adds a learned per-channel shift, without computing any statistic of the activations.

Let $a \in \mathbb{R}^{C}$ be the activation vector of one token, with $C$ channels. Dynamic Tanh computes

$$h = \gamma \odot \tanh(\alpha a) + \beta,$$

where $\alpha$ is one learned scalar for the layer, $\gamma$ and $\beta$ are learned vectors in $\mathbb{R}^{C}$, and $\odot$ is the elementwise product.

```quote
Inspired by the similarity between the shapes of normalization layers and a scaled tanh function, we propose Dynamic Tanh (DyT) as a drop-in replacement for normalization layers. Given an input tensor ${\bm{x}}$, a DyT layer is defined as follows: $$\mathrm{DyT}({\bm{x}})=\bm{\gamma}*\tanh(\alpha{\bm{x}})+\bm{\beta}$$ (2) where $\alpha$ is a learnable scalar parameter that allows scaling the input differently based on its range, accounting for varying $x$ scales (Figure 2). This is also why we name the whole operation “Dynamic” Tanh. $\bm{\gamma}$ and $\bm{\beta}$ are learnable, per-channel vector parameters, the same as those used in all normalization layers—they allow the output to scale back to any scales. This is sometimes considered a separate affine layer; for our purposes, we consider them to be part of the DyT layer, just like how normalization layers also include them.
```

> [!notation]
> - $a$ — the activation vector of one token, before the layer.
> - $C$ — the number of channels, or the embedding dimension of a token.
> - $\alpha$ — the learnable scalar that scales the activation before the hyperbolic tangent.
> - $\gamma$ — the learnable per-channel gain, a vector in $\mathbb{R}^{C}$.
> - $\beta$ — the learnable per-channel shift, a vector in $\mathbb{R}^{C}$.
> - $h$ — the output vector of the layer, in $\mathbb{R}^{C}$.

## Remarks

- One Dynamic Tanh layer replaces one normalization layer, whether in an attention block, in a feed-forward block, or as the final normalization, and the activation functions of the original architecture are left unchanged (Section 4 and Appendix A). The source compares it with layer normalization ([[Layer normalization (definition)]]) and with RMSNorm ([[RMSNorm]]).
- The layer computes no statistics of its input; the source states that it operates on each element of a tensor independently during a forward pass and is not a new type of normalization layer, although it keeps the squashing of extreme values and the near-linear transformation of the central values (Section 4, Remarks). It therefore has no value of `normalizes-over`, while it does not centre and does not use batch statistics.
- The source reports that replacing batch normalization with Dynamic Tanh in ResNet-50 and VGG19 lowers accuracy, so it does not fully substitute for batch normalization in those ConvNets (Appendix D, Table 16).
- The source writes the input tensor as `x` and the channel count as `C`; this note writes the activation vector of one token $a$, since $x$ is an input vector in $\mathbb{R}^{d}$ in this wiki's notation. The source's elementwise product is written `*`, and the note writes it $\odot$.
- The source initializes $\alpha$ to $0.5$ for non-language models and uses separate initial values for the attention and other blocks of language models, with an additional learnable scalar after the embedding (Sections 7.1 and 7.2 and Appendix A). These are training choices of the source's experiments and not part of the definition.