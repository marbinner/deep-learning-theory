---
type: definition
kind: object
family: trained-model
summary: "Mistral AI's open-weight 119-billion-parameter mixture-of-experts model of March 2026, which takes text and images and unifies instruct, reasoning and coding modes."
axis: architecture
source: "[[Introducing Mistral Small 4]]"
locator: "Opening paragraphs; Key architectural details"
# Release
developer: Mistral AI
released: "2026-03-16"
open-weights: true
license: Apache 2.0
modalities: [text, image]
config: https://huggingface.co/mistralai/Mistral-Small-4-119B-2603/raw/main/config.json
# Size
parameters: 1.19e11
active-parameters: 6.5e9
layers: 36
width: 4096
ffn-width: 2048
head-dimension: 128
attention-heads: 32
key-value-heads:
vocabulary: 131072
context-length: 1048576
tied-embeddings: false
# Attention
token-mixer: "[[Multi-head latent attention]]"
layer-pattern:
positional-encoding: ["[[RoPE]]", "[[YaRN]]"]
qk-norm:
# Feed-forward
activation: "[[SiLU]]"
experts: 128
active-experts: 4
shared-experts: 1
routing:
dense-layers: 0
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
data:
# Post-training
post-training:
reasoning-mode: switchable
distilled-from:
review: draft
---

**Mistral Small 4** is a mixture-of-experts language model that Mistral AI released with open weights in March 2026, which takes text and images as input and returns text. Its 36 Transformer blocks have a width of 4096 and use [[Multi-head latent attention]], with 32 query heads of dimension 128, queries compressed to rank 1024 and keys and values compressed to rank 256; positions enter through [[RoPE|rotary position embeddings]], which the released configuration extends with [[YaRN]]. Every block is a mixture-of-experts layer with one shared expert and 128 routed experts of width 2048, of which four act on each token, so that the model has 119 billion parameters in all and 6.5 billion that act on one token, and no block has a dense feed-forward block. The normalization layers are [[RMSNorm]] and the feed-forward activation is [[SiLU]]. Its announcement describes it as the first Mistral model to unify the capabilities of Magistral for reasoning, Pixtral for multimodal input and Devstral for agentic coding, with a reasoning mode that a request turns on or off, and the [[Mistral Small 4 119B A6B|model card]] describes it as unifying the Instruct, Reasoning and Devstral families; both state a context of 256k tokens, while the configuration of the released weights sets the longest position to 1,048,576.

```quote
Today, we are announcing Mistral Small 4. This model is the next major release in the Mistral Small family. Mistral Small 4 is the first Mistral model to unify the capabilities of our flagship models, Magistral for reasoning, Pixtral for multimodal, and Devstral for agentic coding, into a single, versatile model. [...] Mixture of Experts (MoE): 128 experts, with 4 active per token, enabling efficient scaling and specialization. 119B total parameters, with 6B active parameters per token (8B including embedding and output layers). 256k context window, supporting long-form interactions and document analysis.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, whose address is in `config`, and of its `params.json`. The configuration gives 36 layers, a hidden size of 4096, a routed-expert width of 2048, 128 routed experts of which 4 act on a token, one shared expert, no dense feed-forward layer, 32 query heads of dimension 128, a vocabulary of 131,072 tokens, untied input and output embeddings, and a longest position of 1,048,576 tokens. The announcement agrees on the 128 experts, the 4 active experts and the 119 billion parameters; the model card agrees on those and on 6.5 billion active parameters.
- `context-length` follows the configuration, which describes the released weights: `max_position_embeddings` is 1,048,576, reached by a YaRN factor of 128 from an original 8,192. The announcement and the model card both state a context of 256k tokens, and neither explains the difference.
- `active-parameters` follows the model card and the model documentation, which give 6.5 billion. The announcement gives 6 billion active parameters per token, or 8 billion including the embedding and output layers.
- The configuration's `num_key_value_heads` is 32, the same as the number of query heads, but multi-head latent attention keeps no separate key and value head for each: it compresses keys and values into a latent vector of rank 256 and caches that vector with the decoupled key. The entry therefore leaves `key-value-heads` empty.
- `token-mixer` is multi-head latent attention: the configuration carries `q_lora_rank`, `kv_lora_rank`, `qk_nope_head_dim` and `qk_rope_head_dim`, and the model card's recommended vLLM command serves the model with `--attention-backend FLASH_ATTN_MLA`.
- `ffn-width` is the width of one routed expert, the configuration's `moe_intermediate_size` of 2048. The configuration's `intermediate_size` is 12288, and with `first_k_dense_replace` at 0 there is no dense feed-forward block for it to describe.
- `activation` is the configuration's `hidden_act`, silu. Neither the announcement nor the model card names the activation, and neither says whether the feed-forward block is gated, so the entry names [[SiLU]] and not a gated unit.
- `routing` is left empty: the configuration has 128 routed experts and one shared expert, which every token reaches, beside the four routed experts, and its `n_group` and `topk_group` are both 1. No source names the routing rule, and none states how the load of the experts is balanced.
- The announcement and the model card do not state where the normalization stands relative to each block, how the blocks are connected, or whether queries and keys are normalized before their product, so `norm-placement`, `connection` and `qk-norm` are left empty. They also give no number of pretraining tokens, no description of the pretraining data, no optimizer, schedule, batch size or training precision, no multi-token-prediction objective and no post-training recipe, so those properties are empty too.
- `released` is the date of the announcement. The model card gives the Apache 2.0 licence, and the announcement says the model is released under it. The model card and the documentation give the model's active parameters as 6.5 billion, the announcement as 6 billion.
