---
type: definition
kind: object
family: trained-model
summary: "AI21 Labs' open-weight hybrid Transformer-Mamba mixture-of-experts base language model of March 2024, with 52 billion parameters, 12 billion of them active, and a 256K-token context."
axis: architecture
source: "[[lieber2024jamba]]"
locator: "Abstract; Section 2; Section 3.1; Section 4"
# Release
developer: AI21 Labs
released: "2024-03"
open-weights: true
license: Apache 2.0
modalities: text
config: https://huggingface.co/ai21labs/Jamba-v0.1/raw/main/config.json
# Size
parameters: 51570323328
active-parameters: 1.2e10
layers: 32
width: 4096
ffn-width: 14336
head-dimension: 128
attention-heads: 32
key-value-heads: 8
vocabulary: 65536
context-length: 262144
tied-embeddings: false
# Attention
token-mixer: ["[[Mamba]]", "[[Grouped-query attention]]"]
layer-pattern: "4 blocks of 8 layers: 1 attention : 7 Mamba"
positional-encoding: "[[NoPE]]"
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
experts: 16
active-experts: 2
shared-experts:
routing:
dense-layers: 1
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement:
connection:
# Pretraining
training-tokens:
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "An in-house dataset of text from the web, books and code, last updated in March 2024, with quality filters and deduplication"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Jamba** is AI21 Labs' open-weight base language model of March 2024, a decoder with 52 billion parameters in all and 12 billion active that interleaves Transformer attention layers with [[Mamba]] state-space layers and replaces some feed-forward blocks by a mixture of experts. It stacks four Jamba blocks of eight layers, with one [[Grouped-query attention]] layer for every seven Mamba layers, and its hidden size is 4,096. Each attention layer has 32 query heads and 8 key-value heads of width 128, each feed-forward block or expert has a hidden width of 14,336, and the released configuration gives a vocabulary of 65,536 tokens and 262,144 positions. A mixture of 16 experts replaces the feed-forward block on every other layer, and the top 2 experts act on each token. The model applies [[RMSNorm]] in its Mamba layers, uses [[SwiGLU]] in its feed-forward blocks and adds no explicit positional information. It was pretrained on an in-house dataset of web text, books and code last updated in March 2024, and released as a base model without alignment or instruction tuning.

```quote
Jamba is a hybrid decoder architecture that mixes Transformer layers [51] with Mamba layers [17], a recent state-space model (SSM) [19, 18], in addition to a mixture-of-experts (MoE) module [46, 14]. We call the combination of these three elements a Jamba block. [...] We found that with the Mamba layer, positional embeddings or mechanisms like RoPE [47] are not necessary, and so we do not use any explicit positional information. [...] Other architecture details are standard, including grouped-query attention (GQA), SwiGLU activation function [45, 7, 50], and load balancing for the MoE [14]. The vocabulary size is 64K.
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights, `config.json`, at the address in `config`. The report states the same depth as four blocks of eight layers, an attention-to-Mamba ratio of 1:7, a mixture of experts on every other layer with 16 experts of which the top 2 act on a token, a 64K vocabulary and a 256K context. The configuration gives `num_hidden_layers` 32, `hidden_size` 4096, `intermediate_size` 14336, `num_attention_heads` 32, `num_key_value_heads` 8, `vocab_size` 65536, `max_position_embeddings` 262144 and `tie_word_embeddings` false. The report does not state the hidden size, the feed-forward width, the number of attention heads or the key-value heads, so those are read from the configuration.
- The configuration places the attention layers at indices congruent to 4 modulo 8 (`attn_layer_offset` 4, `attn_layer_period` 8), that is, layers 4, 12, 20 and 28 when the first layer is 0, and the experts on the odd indices (`expert_layer_offset` 1, `expert_layer_period` 2), so the first layer has a dense feed-forward block and `dense-layers` is 1.
- The report gives 52 billion total and 12 billion active parameters. The safetensors index of the released weights counts 51,570,323,328 parameters, which is what `parameters` records; the report's 52B is a rounding of that count. `active-parameters` is the report's 12B.
- The model card and the repository metadata give the Apache 2.0 licence, and the report also says that the weights are released under Apache 2.0. The repository of the released weights was created on 2024-03-28, the date of the first version of the report; `released` is its month.
- The report does not state the number of pretraining tokens, the optimizer, the learning-rate schedule, the batch size or the precision of training; those properties are left empty. The released checkpoints are in bfloat16 (`torch_dtype`), which is the precision of the stored weights and not the precision of training.
- The released model is the pretrained base model and did not go through alignment or instruction tuning, as the report and the model card say; `post-training` and `reasoning-mode` are left empty.
- The report states that a router chooses the top 2 experts at each token and that load balancing is used for the MoE, but not how the router scores the experts; `routing` is left empty for want of that rule, and `shared-experts` because no source states shared experts.
- The report does not state whether queries and keys are normalized, where the normalization stands relative to each block, or which connection the blocks use; `qk-norm`, `norm-placement` and `connection` are left empty. It states that RMSNorm is applied in the Mamba layers and calls the other architecture details standard.
- `head-dimension` is the hidden size of 4,096 divided by the 32 query heads.
- `data` is the report's description of the in-house corpus; the report gives neither the number of tokens nor the proportions of its parts.
- The positional-encoding property names [[NoPE]], the catalogue entry for the absence of positional encoding; the report says that no explicit positional information is used.
