---
type: definition
kind: object
family: normalization
summary: "A normalization of the residual branch of a transformer sublayer: the layer input is scaled by a depth-dependent constant, the branch output is added, and a layer normalization follows; it trains transformers to a thousand layers."
axis: architecture
source: "[[wang2022deepnet]]"
locator: "Section 4.1"
variant-of: "[[Layer normalization (definition)]]"
normalizes-over: features
centres: true
learned-scale: true
learned-shift: true
batch-statistics: false
review: draft
---

**DeepNorm** is a normalization of the residual branch of each sublayer of a transformer: the input of the sublayer is scaled by a constant before the branch output is added to it, and a [[Layer normalization (definition)]] is applied to the sum, so the normalization stands after the addition, as in post-normalization. With $z_l$ the residual stream entering sublayer $l$ and $G_l$ the sublayer (attention or feed-forward) with weights $\theta_l$,

$$z_{l+1} = \operatorname{LN}(\alpha\, z_l + G_l(z_l; \theta_l)),$$

where $\operatorname{LN}$ is the layer normalization and $\alpha$ a constant that depends only on the depth of the network; at initialization the weights inside the residual branch are further downscaled by a constant $\beta$, which together with $\alpha$ the source chooses, under an analysis of the model update with stochastic gradient descent, so that the model's output changes by a constant multiple of the step size per step. For an encoder-decoder of $N$ encoder layers and $M$ decoder layers the source sets a pair of constants on each side, written with a subscript for the side in its Figure 2: on the encoder the pair is $0.81 (N^4 M)^{1/16}$ for the residual and $0.87 (N^4 M)^{-1/16}$ for the weights, on the decoder $(3M)^{1/4}$ and $(12M)^{-1/4}$; for an encoder-only or decoder-only model of $N$ layers it sets $(2N)^{1/4}$ and $(8N)^{-1/4}$, the same pair on both sides. Vanilla post-normalization is the case $\alpha = 1$ with no downscaling of the initialization.

```quote
DeepNet is based on the Transformer architecture. Compared to the vanilla Transformer, it uses our new DeepNorm, instead of Post-LN, for each sub-layer. The formulation of DeepNorm can be written as: [...] where $\alpha$ is a constant, and $G_{l}(x_{l},\theta_{l})$ is the function of the $l$-th Transformer sub-layer (i.e., attention or feed-forward network) with parameters $\theta_{l}$. Besides, DeepNet scales the weights $\theta_{l}$ inside residual branches by $\beta$. Notably, both $\alpha$ and $\beta$ are constants that only depend on the architecture, and we provide the derivation in Section 4.3.
```

> [!notation]
> - $z_l$ — the residual stream entering sublayer $l$; $z_{l+1}$ its value after the sublayer. The source writes it $x_l$.
> - $G_l$ — the sublayer $l$: attention or a feed-forward network, with weights $\theta_l$.
> - $\alpha$ — the constant by which the input of the layer normalization is scaled before the residual branch is added; it depends on the depth of the network.
> - $\beta$ — the constant by which the weights inside the residual branch are downscaled at initialization; it depends on the depth of the network.
> - $\operatorname{LN}$ — the layer normalization of [[Layer normalization (definition)]].
> - $N$, $M$ — the number of layers of the encoder and of the decoder, in the constants of the source.

## Remarks

- The layer normalization itself is the one of [[Layer normalization (definition)]]: its statistics are computed over the units of one example, with a learned gain and shift, so the layer behaves the same at training and at inference. What DeepNorm adds is the scaling $\alpha$ of the residual before that normalization, and the downscaling $\beta$ of the branch weights at initialization; the source states that only the weights of the feed-forward networks, of the value projection and of the output projection of the attention are downscaled, and that the query and key projections keep the usual initialization ([[wang2022deepnet]], Section 2).
- The reason for the two constants is the size of the model update. The source proves that under its constants the norm of the update of the model is bounded by a sum over the sublayers of terms proportional to the change of each sublayer's weights divided by $\alpha$ (Theorem 4.2), and that vanilla post-normalization, the case $\alpha = 1$, accumulates the update of every sublayer instead, which its experiments identify as the cause of the instability of deep transformers ([[wang2022deepnet]], Sections 3 and 4.2).
- The bound is derived for stochastic gradient descent under simplifying assumptions — the hidden dimension is set to one, the variance of the sum of the residual and of the branch output is taken to be the sum of their variances, and the branch weights are reduced to scalars — and the source verifies empirically that the constants work for the Adam optimizer ([[wang2022deepnet]], Section 4.3 and Appendix A.2).
- The source writes the residual stream as `x_l`, which is the input of the network in this wiki, so the note writes it $z_l$; it writes the sublayer's function as $G_l$ and its weights as $\theta_l$, as here. Its $\beta$ is a constant of the architecture and not the shift of a normalization, which this wiki writes $\beta_j$ as in [[Batch normalization (definition)]].
- With DeepNorm the source trains transformer encoder-decoder models up to 1,000 layers on machine translation without divergence, where the post-normalization baselines diverge from 50L-50L, and reports that its 200-layer 3.2B-parameter model beats the 48-layer 12B-parameter M2M-100 on a multilingual benchmark of 7,482 translation directions ([[wang2022deepnet]], Sections 5 to 7).
