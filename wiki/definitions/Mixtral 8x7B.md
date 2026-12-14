---
type: definition
kind: object
family: trained-model
summary: "Mistral AI's 46.7-billion-parameter sparse mixture-of-experts language model of December 2023, with 8 experts in each block of which 2 act on each token, released with open weights on Hugging Face as mistralai/Mixtral-8x7B-v0.1."
axis: architecture
source: "[[jiang2024mixtral]]"
locator: "Abstract; Table 1; Sections 2, 2.1 and 4"
# Release
developer: Mistral AI
released: "2023-12-11"
open-weights: true
license: Apache 2.0
modalities: text
config: https://huggingface.co/mistralai/Mixtral-8x7B-v0.1/raw/main/config.json
# Size
parameters: 46.7e9
active-parameters: 12.9e9
layers: 32
width: 4096
ffn-width: 14336
head-dimension: 128
attention-heads: 32
key-value-heads: 8
vocabulary: 32000
context-length: 32768
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
positional-encoding: "[[RoPE]]"
# Feed-forward
activation: "[[SwiGLU]]"
experts: 8
active-experts: 2
shared-experts: 0
routing: "[[Sparsely-gated mixture of experts]]"
dense-layers: 0
# Residual stream
normalization: "[[RMSNorm]]"
# Pretraining
data: "Data extracted from the open Web (release announcement), with the proportion of multilingual data increased relative to Mistral 7B's (Section 3.1)"
review: draft
---

**Mixtral 8x7B** is a decoder-only sparse mixture-of-experts language model in the [[Transformers|Transformer]] architecture, released by Mistral AI with open weights under the Apache 2.0 licence. It has the architecture of [[Mistral 7B]] with the exceptions that it supports a fully dense context of 32768 tokens and that each layer's feed-forward block is a mixture of 8 [[SwiGLU]] experts, of which a router selects 2 for each token and adds their outputs. Its 32 blocks have a width of 4096, 32 query heads and 8 key and value heads of dimension 128, and a vocabulary of 32000 (Table 1); the 32 query heads against 8 key and value heads are those of [[Grouped-query attention]], which the report does not name and which `token-mixer` reads from the released configuration and modelling file and from [[jiang2023mistral|Mistral 7B]], whose architecture this entry follows. The configuration file of the released weights gives the rotary position embeddings, with base $1000000$, and RMSNorm, with epsilon $10^{-5}$. For a token with state $x$, a mixture-of-experts layer computes

$$z = \sum_{i=1}^{N} g_i(x)\,E_i(x), \qquad g_i(x) = \operatorname{softmax}_i\bigl(\operatorname{TopK}(s(x))\bigr),$$

where the layer has $N$ experts $E_i$, the router gives the logits $s(x)$, $\operatorname{TopK}$ keeps the $M$ largest and sets the rest to $-\infty$, and $g_i(x)$ is the gate of expert $i$. The model has 46.7 billion parameters in all, of which 12.9 billion act on one token; the [release announcement](https://mistral.ai/news/mixtral-of-experts/) gives these counts, where the report rounds them to 47 and 13 billion. A chat variant, Mixtral 8x7B – Instruct, was trained by supervised fine-tuning followed by direct preference optimization.

> [!notation]
> - $z$ — the output of a mixture-of-experts layer for one token.
> - $N$ — the number of experts in a mixture-of-experts layer; here 8.
> - $M$ — the number of experts that process one token; here 2.
> - $E_i$ — the feed-forward network of expert $i$.
> - $g_i(x)$ — the gate of expert $i$ for a token with state $x$.
> - $s(x)$ — the vector of router logits of the $N$ experts for a token with state $x$.
> - $\operatorname{TopK}$ — the operator that keeps the $M$ largest entries of $s(x)$ and sets the others to $-\infty$.
> - $\operatorname{softmax}_i$ — the softmax over the $N$ router logits, at expert $i$.

```quote
Mixtral is a sparse mixture-of-experts network. It is a decoder-only model where the feedforward block picks from a set of 8 distinct groups of parameters. At every layer, for every token, a router network chooses two of these groups (the “experts”) to process the token and combine their output additively. [...] In a Transformer model, the MoE layer is applied independently per token and replaces the feed-forward (FFN) sub-block of the transformer block. For Mixtral we use the same SwiGLU architecture as the expert function $E_{i}(x)$ and set $K=2$. This means each token is routed to two SwiGLU sub-blocks with different sets of weights. [...] This formulation is similar to the GShard architecture [21], with the exceptions that we replace all FFN sub-blocks by MoE layers while GShard replaces every other block, and that GShard uses a more elaborate gating strategy for the second expert assigned to each token.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights. It agrees with Table 1 of the report on the depth 32, the width 4096, the feed-forward width 14336, the head dimension 128, the 32 query heads, the 8 key and value heads, the context length 32768 and the vocabulary 32000. The configuration also gives 8 experts, 2 experts per token and untied embeddings, and sets the activation to `silu`, the rotary base to $1000000$ and the RMSNorm epsilon to $10^{-5}$.
- The report rounds the parameter counts to 47 billion in all and 13 billion per token, and says that the first is the sparse parameter count and the second the active count (Abstract; Section 3). The [release announcement](https://mistral.ai/news/mixtral-of-experts/) gives 46.7 billion and 12.9 billion, which this entry uses, and dates the release to 11 December 2023; the configuration does not count the parameters. The [model card](https://huggingface.co/mistralai/Mixtral-8x7B-v0.1) gives about 47 billion and the Apache 2.0 licence, and points to the release announcement for details.
- The report gives no number of pre-training tokens, optimizer, learning-rate schedule, batch size and training precision, and states neither where the normalization layers stand relative to the blocks nor whether the residual connections are present; those properties are left empty. The configuration stores the released weights in bfloat16, which is not a statement about the precision of training.
- The router gate is the top-2 softmax routing that [[Top-k softmax routing]] states, the softmax over the top-2 logits of a linear layer, and the report's formula has no noise term (Section 2.1). The configuration sets `router_aux_loss_coef` to 0.02, an auxiliary router-loss coefficient that the report does not discuss. The entry links the routing to [[Sparsely-gated mixture of experts]], the family's entry for top-$k$ token-choice gating, whose noisy router this model does not report.
- The entry is the base model. The report's Mixtral 8x7B – Instruct is a separate model fine-tuned with supervised fine-tuning and direct preference optimization (Section 4), so `post-training` is left empty here.
- Every feed-forward sub-block is a mixture-of-experts layer: the report says that it replaces all FFN sub-blocks by MoE layers, whereas GShard replaces every other block (Section 2.1), so no layer has a dense feed-forward block. The 8 experts of a layer are all routed, and the report names no shared expert.