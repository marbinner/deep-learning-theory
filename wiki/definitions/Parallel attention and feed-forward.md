---
type: definition
kind: object
family: connection
summary: "The arrangement in which a transformer block applies its attention and feed-forward sublayers to the same input and adds the two outputs to that input, rather than feeding the attention output into the feed-forward sublayer."
axis: architecture
source: "[[chowdhery2023palm]]"
locator: "Section 2, Parallel Layers"
variant-of: "[[Residual connection]]"
topology: residual
streams: 1
mixing: fixed
constraint: "The two sublayer outputs are added with unit weights, so there is no gate and no learned mixing."
review: draft
---

A **parallel attention and feed-forward** block is a [[Residual connection|residual connection]] on which the attention and the feed-forward sublayers read the same input and their outputs are both added to it, instead of the feed-forward sublayer reading the attention output as it does in the [[Transformers|transformer]]. With $x$ the input of the block, $\mathrm{Attn}$ a [[Multi-head attention]] layer, $\mathrm{FFN}$ a [[Position-wise feed-forward network]] and $\operatorname{LN}$ the layer normalization,

$$y = x + \mathrm{Attn}\bigl(\operatorname{LN}(x)\bigr) + \mathrm{FFN}\bigl(\operatorname{LN}(x)\bigr),$$

where the serialized block of the original transformer computes $x + \mathrm{FFN}(\operatorname{LN}(x + \mathrm{Attn}(\operatorname{LN}(x))))$: its attention sublayer reads the input and its feed-forward sublayer reads the state after the attention, so the two sublayers run one after the other. In the parallel block neither sublayer reads the other's output, both read the same state $\operatorname{LN}(x)$ and each writes into $x$ with weight one, so there is one stream, the addition is fixed, and no gate or learned weight mixes the two outputs.

> [!notation]
> - $\mathrm{Attn}$ — the attention layer of the block, a [[Multi-head attention]] layer.
> - $\operatorname{LN}$ — the layer normalization of [[Layer normalization (definition)]], applied to the input of the block before each sublayer.

```quote
Parallel Layers – We use a “parallel” formulation in each Transformer block (Wang & Komatsuzaki, 2021), rather than the standard “serialized” formulation. Specifically, the standard formulation can be written as: $$y=x+\textrm{MLP}(\textrm{LayerNorm}(x+\textrm{Attention}(\textrm{LayerNorm}(x)))$$ Whereas the parallel formulation can be written as: $$y=x+\textrm{MLP}(\textrm{LayerNorm}(x))+\textrm{Attention}(\textrm{LayerNorm}(x))$$
```

## Remarks

- The source writes the two sublayers as `MLP` and `Attention` and the normalization as `LayerNorm`; here they are $\mathrm{FFN}$, $\mathrm{Attn}$ and $\operatorname{LN}$.
- The PaLM report, which states the arrangement with its formula, credits GPT-J (Wang & Komatsuzaki, 2021) for it. GPT-J-6B places its attention layer and its feed-forward layer in parallel, a change the report states was made for decreased communication, and the released weights use it: the configuration file of [[GPT-J-6B]] sets `n_inner` to `null`, the default feed-forward width of four times the model dimension, and the training configuration `configs/6B_roto_256.json` names layer normalization; the code of the released model, `TransformerLayerShard` in Mesh Transformer JAX, normalizes the block input once and adds the attention and feed-forward outputs of that one input, with the residual sum added outside the block. The GPT-J model card says only that each layer consists of one feedforward block and one self attention block, and does not name the arrangement.
- The GPT-NeoX-20B report describes the same block: it computes the attention and feed-forward layers in parallel and sums the results rather than running them in series, for efficiency, because the two results can be reduced locally before a single all-reduce, and it reports the arrangement as giving a 15% throughput increase in Mesh Transformer JAX with comparable loss curves during early training ([[black2022gptneox]], Section 2.1.2). In that implementation the two layer normalizations are untied by an oversight in the code: the feed-forward sublayer reads a second normalization of the same input, $x + \mathrm{Attn}(\operatorname{LN}_1(x)) + \mathrm{FFN}(\operatorname{LN}_2(x))$, which the report says made no difference in small-scale experiments. The PaLM formula above is the tied case, one normalization read by both sublayers.
- The PaLM report gives the reason for the arrangement: the input matrix multiplications of the feed-forward network and of the attention can be fused, which it reports as roughly 15% faster training at large scales, with a small quality degradation at 8B scale and none at 62B scale in its ablations (Section 2).
- `topology` is `residual` and `mixing` is `fixed`: the block is one residual stream, the output of the block is the sum with the input, and the addition carries no learned or input-dependent weight. The `constraint` records that the two sublayer outputs enter with unit weight.
- The source states the arrangement for the transformer block; it states no theorem about it, and the report's ablations are of training speed and quality at the scales it trains, not of what the block computes.
