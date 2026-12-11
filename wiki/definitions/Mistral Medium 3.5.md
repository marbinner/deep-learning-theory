---
type: definition
kind: object
family: trained-model
summary: "Mistral AI's dense 128-billion-parameter multimodal model of May 2026, with 88 blocks of grouped-query attention, a 256k context and a switchable reasoning mode, released with open weights."
axis: architecture
source: "[[Mistral Medium 3.5 128B]]"
locator: "Model card, header; announcement, 22 May 2026"
# Release
developer: Mistral AI
released: "2026-05-22"
open-weights: yes
license: "Modified MIT"
modalities: [text, image]
config: https://huggingface.co/mistralai/Mistral-Medium-3.5-128B/raw/main/config.json
# Size
parameters: 1.28e11
active-parameters: 1.28e11
layers: 88
width: 12288
ffn-width: 28672
head-dimension: 128
attention-heads: 96
key-value-heads: 8
vocabulary: 131072
context-length: 262144
tied-embeddings: no
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: ["[[RoPE]]", "[[YaRN]]"]
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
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

**Mistral Medium 3.5** is a dense multimodal language model of Mistral AI with a vision encoder, released with open weights in May 2026: 128 billion parameters, 88 blocks of width 12,288, a context of 262,144 tokens, text and images as input and text as output. Each block holds [[Grouped-query attention]] with 96 query heads and 8 key and value heads of dimension 128, and a feed-forward block of width 28,672 under the [[SwiGLU]] activation; every sub-layer is preceded by [[RMSNorm]], positions are carried by [[RoPE]] with [[YaRN]] scaling of factor 64 from 4,096 positions, and the input and output embeddings are untied. What is particular to it is that one set of weights merges instruction-following, reasoning and coding — Mistral AI calls it the first flagship merged model — with reasoning effort set per request to `none` or `high`, and a vision encoder trained from scratch for variable image sizes and aspect ratios. The released checkpoint is quantized to FP8, apart from the vision tower, the multimodal projector and the language-model head.

```quote
Mistral Medium 3.5 is our first flagship merged model. It is a dense 128B model with a 256k context window, handling instruction-following, reasoning, and coding in a single set of weights. Mistral Medium 3.5 replaces its predecessor Mistral Medium 3.1 and Magistral in Le Chat. It also replaces Devstral 2 in our coding agent Vibe. [...]
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, and they agree with `params.json` of the same repository on the depth, the width, the feed-forward width, the query and key-value heads, the head dimension, the vocabulary, the context length and the untied embeddings. The configuration and `params.json` are read at the addresses of the released files; the model card states the size and the context window and none of the other architectural numbers.
- The configuration gives 96 query heads and 8 key and value heads, so twelve query heads share each key and value head, which is [[Grouped-query attention]]. Its `sliding_window` is null, so all 88 layers carry full attention and `layer-pattern` is left empty.
- The configuration sets `rope_type` `yarn` with factor 64 from `original_max_position_embeddings` 4096 and a rotary base of 1,000,000, so the positions beyond the pretraining length are extended by [[YaRN]]. The model card records that an earlier version of the configuration had an incorrect entry that degraded long-context performance and that it was corrected; this entry reads the corrected file.
- The configuration's `quantization_config` gives `quant_method` `fp8` and keeps the vision tower, the multimodal projector and the language-model head out of the quantization (`modules_to_not_convert`); `params.json` gives `qformat_weight` `fp8_e4m3`. That is the format of the released checkpoint; no source states the number formats of training, so `precision` is left empty.
- The model is dense: `params.json` has `moe` null, every block has one `mlp` with `gate_proj`, `up_proj` and `down_proj`, and the release has no expert tensor. `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are therefore left empty, and `active-parameters` equals `parameters` because every parameter acts on a token.
- The vision tower is a Pixtral encoder of 48 layers, width 1,664, 16 heads of dimension 104, an image size of 1,540 and a patch size of 14, followed by a patch-merge projector of merge size 2. It is not part of the 88 language-model blocks.
- `parameters` is the 128B of the model card. The safetensors index of the release gives 127,704,211,408 parameters in all, scale tensors included, and the Hugging Face page of the repository rounds the count to 128B.
- No source states a normalization of queries and keys before their product, and the release has no query-key normalization tensor, so `qk-norm` is left empty.
- No released file states the connection of a block to its input, so `connection` is left empty.
- No source states the number of pretraining tokens, the pretraining data, the optimizer, the learning-rate schedule, the batch size or whether the model predicts more than the next token, so those properties are left empty.
- The model card calls Mistral Medium 3.5 a merged model and says that it replaces Mistral Medium 3.1 and Magistral, but it names no method of post-training and no model whose outputs these weights were trained on, so `post-training` and `distilled-from` are left empty. The card does not describe the merge as a distillation.
- `reasoning-mode` is switchable: the card says that reasoning effort is configurable per request, `none` or `high`, so the same weights answer with or without reasoning.
- `released` is the date of Mistral AI's announcement ([[Mistral Medium 3.5 announcement]]), 22 May 2026.
- `modalities` is text and image input with text output, from the card's "Multimodal input".
