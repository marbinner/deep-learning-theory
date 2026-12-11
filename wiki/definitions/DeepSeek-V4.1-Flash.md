---
type: definition
kind: object
family: trained-model
summary: "DeepSeek-AI's open-weight multimodal mixture-of-experts model of September 2026, with a 20-layer causal encoder and a 20-layer decoder, compressed sparse attention, a four-bit KV cache and 45T pretraining tokens."
axis: architecture
source: "[[deepseek2026flash]]"
locator: "Section 2.1; Section 4.2.1"
# Release
developer: DeepSeek-AI
released: "2026-09"
open-weights: true
license: MIT
modalities: [text, image]
config: https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash/raw/main/config.json
# Size
parameters: 7.63e11
active-parameters: 1.6e10
layers: 40
width: 5120
ffn-width: 2304
head-dimension: 512
attention-heads: 64
key-value-heads: 1
vocabulary: 129280
context-length: 1048576
tied-embeddings: false
# Attention
token-mixer: "[[Sliding-window attention]]"
layer-pattern: "2 SWA-only : 18 encoder CSA2 in 3 groups of 1 Full + 5 Reuse : 20 decoder CSA2, 1 Full + 3 Reuse then 4 groups of 1 Reindex + 3 Reuse"
positional-encoding: ["[[RoPE]]", "[[YaRN]]"]
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
experts: 384
active-experts: 6
shared-experts: 1
routing: "[[DeepSeekMoE]]"
dense-layers: 0
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Manifold-constrained hyper-connections]]"
# Pretraining
training-tokens: 4.5e13
optimizer: "[[Muon]]"
schedule:
batch-size: 100.6 million tokens
precision:
multi-token-prediction: false
data: "Text-only web data and multimodal data (image-text pairs, interleaved image-text documents and domain-specific visual data) in a 7:1 token ratio"
# Post-training
post-training: "[[Group relative policy optimization]]"
reasoning-mode: switchable
distilled-from:
review: draft
---

**DeepSeek-V4.1-Flash** is a multimodal mixture-of-experts Transformer language model that DeepSeek-AI released with open weights in September 2026, with 552 billion backbone parameters, 196 billion parameters in Engram conditional-memory tables, and contexts of up to 1,048,576 tokens. Its 40 blocks form a causal encoder of 20 layers and a decoder of 20 layers, and the decoder's global keys and values are projected from the hidden state of the last encoder layer rather than from its own hidden states,

$$C_l = h_{L/2} P_l, \qquad Z_l = h_{L/2} Q_l, \qquad l > L/2,$$

so that prefill computes only the encoder for global attention and approximately reconstructs the decoder's sliding-window keys and values by replaying only the last 128 tokens, and 8 billion parameters act on a token during prefill and 16 billion during decode. The first two layers use sliding-window attention alone, and every other layer combines a sliding window of 128 tokens with Compressed Sparse Attention 2, which shares global keys, values and indexer keys across layers and, in Reuse Mode, reuses the top-512 index selections of a preceding layer. Every block is a mixture of experts with one shared and 384 routed experts of width 2304, six of which act on a token, under a [[SwiGLU]] activation clamped at 10 and [[RMSNorm]] before each block, and four residual streams are mixed by [[Manifold-constrained hyper-connections]]. Positions are encoded by [[RoPE]]; the released configuration sets [[YaRN]] scaling, which the report does not mention. Two Engram modules sit at layers 1 and 14, and a DSpark drafter trained after pretraining serves speculative decoding. The model was pretrained on 45 trillion tokens of text and multimodal data with [[Muon]] for the weight matrices of linear transformations, head-wise for the query and key weights, [[AdamW]] for the normalization weights and a Sinkhorn-balanced momentum update for the embeddings, the prediction head and the Engram tables, and post-trained by supervised fine-tuning, reinforcement learning with group-relative advantages and on-policy distillation.

> [!notation]
> - $h_l$ — the hidden state of layer $l$ of the language backbone; the report writes `H_l`.
> - $C_l$ — the main key-value entries that decoder layer $l$ attends over.
> - $Z_l$ — the compression weights that go with those entries.
> - $P_l$, $Q_l$ — the projection weights of decoder layer $l$ that map the encoder hidden state to $C_l$ and $Z_l$; the report writes `W_l^{KV}` and `W_l^{Z}`.

```quote
DeepSeek-V4.1-Flash is a multimodal mixture-of-experts (MoE) Transformer that takes images and text as input and generates text autoregressively. Its language backbone comprises 40 causal Transformer layers, organized into a 20-layer causal encoder followed by a 20-layer decoder. Each layer incorporates both global attention and sliding window attention (SWA), except for the first two layers, which use SWA only. A vision encoder and an MLP projector convert images into visual embeddings that are processed jointly with text embeddings, with multimodal data incorporated from the start of language-model pre-training. Overall, DeepSeek-V4.1-Flash has 552B backbone parameters and 196B Engram parameters, activating 8B parameters per token during prefill and 16B during decode.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, which gives a hidden size of 5120, 40 layers, 64 query heads, a head dimension of 512, one key and value head, a vocabulary of 129,280 tokens, a maximum of 1,048,576 positions, 384 routed and one shared expert of width 2304, six active experts, four residual streams and a sliding window of 128 tokens. Its `rope_scaling` sets YaRN with factor 16 from 65,536 positions, which the report does not mention. It agrees with Section 4.2.1 of the report on the depth, the width, the query heads, the head dimension, the experts and the window. The report gives the head dimension as 512 and the query compression dimension as 1280 but no number of key and value heads; the configuration gives one.
- The report counts 552 B backbone parameters and 196 B Engram parameters. The [model card](https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash) of the released weights lists 763 B parameters in all, the count of every tensor in the release, and the entry gives that total; the same card gives the MIT licence.
- The report activates 8 B parameters per token during prefill and 16 B during decode, and its Table 1 writes "8B/16B". The entry gives the decode figure as `active-parameters`, because that is the number that acts on a token when the model generates.
- The model uses three optimizers: Muon for the weight matrices of linear transformations, head-wise for the query and key weights, AdamW for the normalization weights and other non-matrix parameters, and a Sinkhorn-balanced momentum update for the Engram tables, the token embedding and the prediction head. The `optimizer` property of the family names one entry, and the entry gives Muon, the optimizer of the weight matrices.
- Routing is DeepSeekMoE with a modality-specific auxiliary-loss-free load balancing: image and text tokens use separate correction biases, updated independently after each step, while the router scores weight the selected experts. The `routing` property names one entry, and the entry gives DeepSeekMoE.
- Compressed Sparse Attention 2, the global attention of every layer after the first two, is not an entry of the `token-mixer` family, so `token-mixer` names only the sliding-window attention that every layer carries.
- The report states FP8 for the Engram tables and their projections, FP4 with quantization-aware training for the main KV cache and FP8 for the SWA KV cache, and it gives no number format for the dense training computation. `precision` is therefore left empty.
- The learning rate is warmed up over 2,000 steps, held at 2.6e-4 until 28T tokens, decayed by a cosine schedule to 2.6e-5 between 28T and 40T tokens, and held at 2.6e-5 from 40T to 45T tokens. No entry of the `schedule` family describes this shape, so `schedule` is left empty.
- The report omits the MTP module during backbone pretraining and trains DSpark separately afterwards, so `multi-token-prediction` is false; the configuration's `num_nextn_predict_layers` is 3, and the report describes DSpark as three Transformer blocks.
- Neither the report nor the configuration states a normalization of queries and keys before their product, so `qk-norm` is left empty.
- The report does not say whether the 196 B Engram parameters are counted among the 8 B and 16 B parameters that act on a token.
