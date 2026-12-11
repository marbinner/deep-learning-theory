---
type: definition
kind: object
family: trained-model
summary: "Mistral AI's 7-billion-parameter Transformer language model of September 2023, with grouped-query attention, a 4096-token sliding window and open weights under the Apache 2.0 licence."
axis: architecture
source: "[[jiang2023mistral]]"
locator: "Section 2, Table 1; the configuration file of the released weights"
# Release
developer: Mistral AI
released: "2023-09-27"
open-weights: true
license: Apache 2.0
modalities: text
config: https://huggingface.co/mistralai/Mistral-7B-v0.1/raw/main/config.json
# Size
parameters: 7e9
active-parameters:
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
token-mixer: ["[[Grouped-query attention]]", "[[Sliding-window attention]]"]
layer-pattern: "all 32 layers sliding-window, window 4096"
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[SiLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data:
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Mistral 7B** is a Transformer language model of 7 billion parameters that Mistral AI released in September 2023 with its weights under the Apache 2.0 licence. Its 32 blocks have a width of 4096, grouped-query attention with 32 query heads and 8 key and value heads of dimension 128, and a feed-forward block of width 14,336. Every layer restricts attention to a window of the 4096 most recent positions, so that a hidden state at the last layer reaches about 131,000 tokens back, and the keys and values are kept in a cache of the window's size, in which the entry for a position replaces the entry a window before it. The normalization is [[RMSNorm]], applied to the input of each of the two sublayers of a block, the position of a token enters through [[RoPE|rotary position embeddings]], the feed-forward block gates one [[SiLU]] projection by a second, and the input and output embeddings are untied over a vocabulary of 32,000 tokens. The report gives no pretraining data, no number of training tokens and no optimizer, schedule or batch size.

```quote
We introduce Mistral 7B, a 7–billion-parameter language model engineered for superior performance and efficiency. [...] Our model leverages grouped-query attention (GQA) for faster inference, coupled with sliding window attention (SWA) to effectively handle sequences of arbitrary length with a reduced inference cost. [...] Mistral 7B is based on a transformer architecture [27]. [...] Our models are released under the Apache 2.0 license.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights. It agrees with Table 1 of the report on the depth of 32, the width of 4096, the feed-forward width of 14,336, the 32 query heads, the 8 key and value heads, the vocabulary of 32,000 tokens and the window of 4096.
- The context length is the one point on which the report and the configuration differ: Table 1 gives 8192, and the configuration sets `max_position_embeddings` to 32768, which the entry takes, because the configuration describes the released weights. The `locator` names both places, and the report's own number is the one that the paper note gives.
- Table 1 gives the head dimension as `head_dim` 128. The configuration has no key for it, and its width of 4096 over 32 query heads gives the same number.
- The report gives 7 billion parameters and no date; the [release announcement](https://mistral.ai/news/announcing-mistral-7b/) of 27 September 2023 gives 7.3 billion, and the [model card](https://huggingface.co/mistralai/Mistral-7B-v0.1) of the released weights gives 7 billion. The entry takes the report's 7 billion, the number of its `source`.
- The report does not say where the normalization stands or how the feed-forward block is built. The configuration gives `rms_norm_eps` and `hidden_act: silu`, and the published index of the weights names `input_layernorm` and `post_attention_layernorm` in every layer, one before each sublayer, and the three projections `gate_proj`, `up_proj` and `down_proj` of a gated feed-forward block. The entry names the activation that the configuration gives, the SiLU on the gate of that block, and not a gated unit of its own.
- The index of the weights names no normalization of queries or keys, and no source states one, so `qk-norm` is empty.
- The report and the configuration name no routed experts, so the entry leaves `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` empty, and leaves `active-parameters` empty too.
- The report discloses no pretraining data, number of tokens, optimizer, schedule, batch size or numerical precision, and nothing of post-training for the base model; the chat variant that it fine-tunes on instruction datasets is not this entry. Those properties are therefore empty. The configuration's `torch_dtype` of `bfloat16` is the format of the released weights, not of training, so `precision` is empty too.
