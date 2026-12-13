---
type: definition
kind: object
family: trained-model
summary: "Mistral AI's 12-billion-parameter open-weight multimodal model of September 2024, a Mistral Nemo decoder with a 400M-parameter vision encoder for variable image sizes, on Hugging Face as mistralai/Pixtral-12B-2409."
axis: architecture
source: "[[Pixtral 12B model card]]"
locator: "Model Card for Pixtral-12B-2409, Key features; the announcement, 17 September 2024"
# Release
developer: Mistral AI
released: "2024-09-17"
open-weights: true
license: "Apache 2.0"
modalities: [text, image]
config: https://huggingface.co/mistralai/Pixtral-12B-2409/raw/main/params.json
# Size
parameters: 1.27e10
active-parameters:
layers: 40
width: 5120
ffn-width: 14336
head-dimension: 128
attention-heads: 32
key-value-heads: 8
vocabulary: 131072
context-length: 131072
tied-embeddings:
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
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
norm-placement:
connection:
# Pretraining
training-tokens:
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "Interleaved image and text data; the pretraining data is not further described."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Pixtral 12B** is a natively multimodal decoder-only Transformer of Mistral AI, released with open weights on 17 September 2024 under the Apache 2.0 licence: a 12-billion-parameter language model that reads images and writes text, trained with interleaved image and text data ([the announcement](https://mistral.ai/news/pixtral-12b/)). Its language part has 40 blocks of width 5,120, each with [[Grouped-query attention]]: 32 query heads and 8 key and value heads of dimension 128, so that four query heads share each key and value head. The feed-forward block is a [[SwiGLU]] gated linear unit of width 14,336, and positions enter through [[RoPE]] with a base frequency of 1,000,000,000; the released configuration gives these numbers. Images enter through a separate 400M-parameter vision encoder of 24 layers and width 1,024, trained from scratch, which reads images at their native resolution and aspect ratio and turns each 16×16 patch into one image token; the released checkpoint carries a linear adapter that maps the encoder's output into the text stream. The announcement says the decoder is based on Mistral Nemo and that Pixtral was trained to be a drop-in replacement for it, and that the architecture lets it process any number of images with arbitrary sizes in its large context window of 128K tokens.

```quote
Pixtral has two components: the Vision Encoder, which tokenizes images, and a Multimodal Transformer Decoder, which predicts the next text token given a sequence of text and images. The model is trained to predict the next text token on interleaved image and text data.
```

## Remarks

- The entry rests on the model card of the released weights, [[Pixtral 12B model card]], on the announcement of 17 September 2024, [[Announcing Pixtral 12B]], and on the configuration file `params.json` of the released weights, whose address is in `config`; the numbers of the architecture are read from the configuration.
- The numbers of the architecture are those of the configuration file of the released weights, `params.json`: `dim` 5,120, `n_layers` 40, `head_dim` 128, `hidden_dim` 14,336, `n_heads` 32, `n_kv_heads` 8, `rope_theta` 1,000,000,000, `vocab_size` 131,072, `max_position_embeddings` 131,072, and the `vision_encoder` block with `hidden_size` 1,024, `patch_size` 16, `intermediate_size` 4,096, `num_hidden_layers` 24, `num_attention_heads` 16 and `rope_theta` 10,000. The model card states the size (12B plus a 400M vision encoder), the 128k sequence length and the licence, and none of the other architectural numbers.
- The configuration gives 32 query heads and 8 key and value heads, so four query heads share each key and value head, which is [[Grouped-query attention]].
- The feed-forward blocks are gated: the safetensors of the release give each block three projections, `w1` and `w3` of width 14,336 and `w2` back to 5,120, which is [[SwiGLU]]; the card of Mistral Nemo names the SwiGLU activation of the Nemo decoder, and the announcement says the Pixtral decoder is based on Mistral Nemo.
- The safetensors header gives each block two normalization vectors, `attention_norm` and `ffn_norm`, before its attention and before its feed-forward layer. No source states the kind of normalization Pixtral uses: the entry links [[RMSNorm]] as the normalization of the Nemo decoder the announcement says the decoder is based on, which the [[Mistral NeMo 12B|Mistral NeMo 12B]] entry records from the configuration and the index of the Nemo weights, whose names are `input_layernorm` and `post_attention_layernorm`. The header gives no query-key normalization tensor, so `qk-norm` is left empty. The header also names no norm on the output of the final layer beyond those of the blocks, and no residual connection, so `norm-placement` and `connection` stay empty.
- The vision encoder is a 24-layer transformer of width 1,024 with 16 heads (of dimension 64, the width over the number of heads, which the configuration does not state), a patch convolution of 16×16, a feed-forward width of 4,096 and its own [[RoPE]] of base 10,000. It is not part of the 40 language-model blocks. Neither the announcement nor the card names an adapter; the safetensors header of the checkpoint does: it gives `vision_language_adapter.w_in` [5120, 1024] and `w_out` [5120, 5120], each with a bias, a linear adapter of width 5,120 that maps the encoder's output into the text stream, and its 31,467,520 parameters are counted with the rest below.
- `parameters` is the count of the safetensors header of the released checkpoint, 12,682,739,712 in all: 12,247,782,400 in the language model, 403,489,792 in the vision encoder and 31,467,520 in the adapter. The announcement says the decoder is based on Mistral Nemo and that Pixtral was trained to be a drop-in replacement for it. The 363 language-model tensors of the two released checkpoints have the same names and the same shapes, which is what the shape of a drop-in replacement looks like; the entry does not claim that the weights are the ones of Nemo, and the two configurations differ in the rotary base (1,000,000 against 1,000,000,000). The card gives the count as 12B parameters plus a 400M-parameter vision encoder, and 1.27e10 is the entry's rounding of the exact count of the checkpoint.
- The input embedding and the output layer have the same shape, 131,072 × 5,120, but the configuration states no tying and the checkpoint stores the two weights separately, so `tied-embeddings` is left empty.
- The announcement gives no number of training tokens, no optimizer, no learning-rate schedule, no batch size and no training precision, and no post-training recipe, so those properties are left empty. The entry is about the instruction-tuned weights, `mistralai/Pixtral-12B-2409`. The card gives no post-training recipe, so `post-training` is empty; the Hugging Face repository names `mistralai/Pixtral-12B-Base-2409` as its base model, a tag added after the release (the capture of 4 October 2024 has none), and neither the card nor the base repository describes the fine-tuning.
- The announcement says the model is trained on interleaved image and text data and gives no further description of the data, so `data` names what the announcement says and no more.
- The announcement names no technical report on arXiv; the entry rests on the model card and the announcement, and the numbers of the architecture are read from the configuration file.
- The release date is the date of the announcement, 17 September 2024; the repository was created on 11 September 2024 (Hugging Face API), but the announcement is the release.
