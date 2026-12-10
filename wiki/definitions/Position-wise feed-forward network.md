---
type: definition
kind: object
summary: A position-wise feed-forward network is two linear maps with a ReLU between them, applied to every token separately and identically, with an inner dimension four times the model dimension.
source: "[[vaswani2017attention]]"
locator: "Section 3.3, Eq. (2)"
review: draft
---

The **position-wise feed-forward network** acts on one token vector $x \in \mathbb{R}^{d_{\text{model}}}$ as

$$\mathrm{FFN}(x) = \max(0,\, xW_1 + b_1)\, W_2 + b_2,$$

with $W_1 \in \mathbb{R}^{d_{\text{model}} \times d_{\mathrm{ff}}}$, $b_1 \in \mathbb{R}^{d_{\mathrm{ff}}}$, $W_2 \in \mathbb{R}^{d_{\mathrm{ff}} \times d_{\text{model}}}$ and $b_2 \in \mathbb{R}^{d_{\text{model}}}$, and $d_{\mathrm{ff}} = 2048$ in the original model against $d_{\text{model}} = 512$. The same two linear maps are applied to every position separately and identically, and different layers use different parameters. It is the second sub-layer of every block of the [[Transformers|transformer]], after the [[Multi-head attention|multi-head attention]] sub-layer.

> [!notation]
> - $d_{\mathrm{ff}}$ — the inner dimension of the feed-forward network: $2048$ in the original model, four times $d_{\text{model}}$.
> - $W_1, W_2$ — the two weight matrices of the feed-forward network.
> - $b_1, b_2$ — the two bias vectors of the feed-forward network.
> - $\mathrm{FFN}$ — the position-wise feed-forward network: the map this note defines.

```quote
In addition to attention sub-layers, each of the layers in our encoder and decoder contains a fully connected feed-forward network, which is applied to each position separately and identically. This consists of two linear transformations with a ReLU activation in between. $$\mathrm{FFN}(x)=\max(0,xW_{1}+b_{1})W_{2}+b_{2}$$ (2) While the linear transformations are the same across different positions, they use different parameters from layer to layer. [...] The dimensionality of input and output is $d_{\text{model}}=512$, and the inner-layer has dimensionality $d_{ff}=2048$.
```

## Remarks

- The layer is a two-layer network applied to each token on its own, with no mixing between tokens: all of the mixing between tokens happens in the attention sub-layers. The paper describes it as two convolutions with kernel size one.
- The fourfold expansion is the paper's choice, not a theorem; the variation study (Table 3) does not vary it, so no number in the paper says what a different inner dimension would do.
- What a trained feed-forward network computes is not known in general. The constructions of [[vonoswald2023transformers]] and [[akyurek2023what]] place the gradient step inside the attention layer's output, and neither of those two papers attributes the fitted function to the feed-forward layers; the planned page on the [[Attention mechanism|attention mechanism]] collects what is known about what each sub-layer computes.