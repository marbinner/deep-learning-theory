---
type: definition
kind: object
family: trained-model
summary: "The Qwen team's open-weight hybrid-attention mixture-of-experts language model of September 2025, with 80 billion parameters of which 3 billion act on a token."
axis: architecture
source: "[[Qwen3-Next-80B-A3B-Instruct model card]]"
locator: "Model Overview"
# Release
developer: "Alibaba's Qwen team"
released: "2025-09"
open-weights: true
license: Apache 2.0
modalities: text
config: https://huggingface.co/Qwen/Qwen3-Next-80B-A3B-Instruct/raw/main/config.json
# Size
parameters: 8.0e10
active-parameters: 3.0e9
layers: 48
width: 2048
ffn-width: 512
head-dimension: 256
attention-heads: 16
key-value-heads: 2
vocabulary: 151936
context-length: 262144
tied-embeddings: false
# Attention
token-mixer: "[[Gated DeltaNet]]"
layer-pattern: "12 x (3 Gated DeltaNet : 1 Gated Attention)"
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[SiLU]]"
experts: 512
active-experts: 10
shared-experts: 1
routing:
dense-layers: 0
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement:
connection:
# Pretraining
training-tokens: 1.5e13
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction: true
data:
# Post-training
post-training:
reasoning-mode: none
distilled-from:
review: draft
---

**Qwen3-Next-80B-A3B-Instruct** is the Qwen team's open-weight causal language model, the instruct member of the Qwen3-Next series: a decoder-only Transformer with 48 blocks of width 2048, 80 billion parameters in all and 3 billion that act on one token. What is particular to it is a hybrid token mixer. Every group of four blocks has three that use [[Gated DeltaNet]], a linear attention layer whose matrix-valued state is decayed and updated by the gated delta rule, and one that uses [[Gated attention|Gated Attention]], with 16 query heads and 2 key and value heads of dimension 256, of which 64 dimensions are rotated; the card says that this combination enables efficient modelling of ultra-long contexts. Every block sends its tokens to a mixture of 512 routed experts of intermediate dimension 512, of which 10 act on each token, beside one expert that acts on every token, and a multi-token-prediction objective is trained with the model, which the card says improves pretraining and accelerates inference. The card also lists stability techniques, among them a zero-centered and weight-decayed layernorm. The model was pretrained on 15 trillion tokens and post-trained into an instruct model that answers without a reasoning mode, and it is made for 262,144 tokens of context, extensible to 1,010,000 with [[YaRN]].

```quote
Qwen3-Next-80B-A3B-Instruct has the following features: Type: Causal Language Models Training Stage: Pretraining (15T tokens) & Post-training Number of Parameters: 80B in total and 3B activated [...] Hidden Dimension: 2048 Number of Layers: 48
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, whose address is in `config`. It agrees with the card on the depth of 48, the width of 2048, the 16 query heads and 2 key and value heads of dimension 256, the 512 routed experts of width 512 with 10 active and one shared, and the context length of 262,144, and it gives what the card does not: a vocabulary of 151,936 tokens, untied input and output embeddings, the SiLU activation in `hidden_act`, and a full-attention interval of 4 layers. The 15T training tokens and the multi-token-prediction objective are the card's; the configuration states neither.
- `layer-pattern` is the card's hybrid layout, `12 * (3 * (Gated DeltaNet -> MoE) -> 1 * (Gated Attention -> MoE))`: in each group of four blocks the first three mix tokens with Gated DeltaNet and the fourth with Gated Attention, and every block has a mixture-of-experts feed-forward layer. The configuration's `full_attention_interval` of 4 agrees.
- The configuration has no dense feed-forward layer: `mlp_only_layers` is empty and `decoder_sparse_step` is 1, so all 48 blocks are mixture-of-experts blocks and `dense-layers` is 0.
- `ffn-width` is the width of one routed expert, the configuration's `moe_intermediate_size` of 512, which the card calls the expert intermediate dimension; the shared expert has the same width, `shared_expert_intermediate_size` of 512. The configuration's `intermediate_size` is 5120, the width of the dense feed-forward block that this model has in no layer.
- The card says only that the stabilization includes a "zero-centered and weight-decayed layernorm", and the configuration's `rms_norm_eps` of 1e-06 is the one sign of what the normalization is; the entry links [[RMSNorm]] for that reason and leaves `norm-placement` empty, because neither source says where the normalization stands relative to a block.
- `token-mixer` names [[Gated DeltaNet]] alone: the other block in four uses [[Gated attention|Gated Attention]], a softmax attention whose output is gated. The entry therefore undercounts the token mixers of the model, and `layer-pattern` carries the full alternation.
- `head-dimension`, `attention-heads` and `key-value-heads` are those of the Gated Attention blocks: 256, 16 query heads and 2 key and value heads, of which 64 dimensions are rotated. The Gated DeltaNet blocks have 32 value heads and 16 query and key heads of dimension 128 (Model Overview).
- The gated delta rule that the [[Gated DeltaNet]] layers apply is Eq. (10) of [[yang2025gated]]: the matrix-valued state is first scaled by a data-dependent decay and then updated by the delta rule, and the paper reads the decay as an adaptive weight decay in the test-time gradient step that the rule implements.
- The card does not say how tokens are routed to the experts, so `routing` is empty; the configuration sets a router auxiliary-loss coefficient of 0.001 and `norm_topk_prob` to true, which says that a load-balancing loss is used but not which rule the router follows.
- The card gives no optimizer, learning-rate schedule, batch size or training precision, so those four properties and `data` are empty. It also states nothing about the residual connections, so `connection` is empty.
- Neither source says whether the queries and keys are normalized before their product, so `qk-norm` is empty. The card names post-training as a stage but no method of it, so `post-training` is empty.
- `parameters` and `active-parameters` are the card's 80B and 3B. The safetensors record of the repository counts 81,324,862,720 parameters in bfloat16, which include the embeddings and the output layer; the card's 79B is the count without them.
- `released` is the month of the date the repository of the released weights was created, 2025-09-09, which the Hugging Face record gives; the card states no date. The licence is the card's `apache-2.0`.
- The card describes the instruct model, which supports only the non-thinking mode and emits no reasoning blocks; the thinking variant of the same size is a separate model with its own card, and this entry is not it.
- The context length of 262,144 is the configuration's `max_position_embeddings` and the card's native length; the card reports that YaRN extends it to 1,010,000 tokens, which is not a property of the released configuration, whose `rope_scaling` is null.
