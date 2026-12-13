---
type: definition
kind: object
family: trained-model
summary: "Meta's 11-billion-parameter open-weight model of September 2024 that reads images and writes text: a Llama 3.1 language model with a cross-attention vision adapter and a ViT image encoder."
axis: architecture
source: "[[Llama 3.2 Vision model card]]"
locator: "Model Information and Model Architecture for the collection and the adapter; Section 7.2 of the report for the vision design; the configuration file of the released weights (`config`) for the architecture numbers"
# Release
developer: Meta
released: "2024-09-25"
open-weights: true
license: "Llama 3.2 Community License"
modalities: [image, text]
config: https://huggingface.co/meta-llama/Llama-3.2-11B-Vision/raw/main/config.json
# Size
parameters: 10642941475
active-parameters:
layers: 40
width: 4096
ffn-width: 14336
head-dimension:
attention-heads: 32
key-value-heads: 8
vocabulary: 128256
context-length: 131072
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern: "a cross-attention adapter layer in the 8 layers at index 3, 8, 13, 18, 23, 28, 33 and 38 (`text_config.cross_attention_layers`)"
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
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "6B image and text pairs, with a pretraining data cutoff of December 2023; the instruction tuning data adds publicly available vision instruction datasets and over 3M synthetically generated examples."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Llama 3.2 11B Vision** is Meta's open-weight multimodal model of 25 September 2024 that reads images and text and writes text, the smaller of the two models of the Llama 3.2-Vision collection ([the model card](https://huggingface.co/meta-llama/Llama-3.2-11B-Vision)). It is built on top of the Llama 3.1 text-only model, a dense Transformer language model, and gives it image recognition through a separately trained vision adapter of cross-attention layers that feed the representations of an image encoder into the core language model. Its 40 blocks of width 4,096 carry [[Grouped-query attention]] with 32 query heads and 8 key and value heads, a [[SwiGLU]] feed-forward block of width 14,336, [[RMSNorm]] normalization and [[Residual connection|residual connections]], and positions enter through [[RoPE]] with a base frequency of 500,000 and the Llama 3 rope scaling of the released configuration; the tokenizer has 128,256 tokens and the model is made for a context of 131,072 tokens (128K). The released configuration places a cross-attention adapter layer in the eight layers at index 3, 8, 13, 18, 23, 28, 33 and 38 (`text_config.cross_attention_layers`), and the released weights give those layers 32 query heads and 8 key and value heads of dimension 128 like the self-attention layers, while a linear projector maps the 7,680-dimensional image features of the encoder into the residual stream. The image encoder of the released weights has 32 layers of width 1,280 with 16 heads, 8 of them global, 14-pixel patches and [[GELU]] feed-forward blocks of width 5,120, and the whole model has 10,642,941,475 parameters, which the card rounds to 11B (10.6). The card gives the pretraining data as 6B image and text pairs with a cutoff of December 2023 and no token count, so `training-tokens` is left empty; the card describes pretrained and instruction-tuned versions of the 11B model and gives benchmarks for both, and the instruction-tuned versions are post-trained with supervised fine-tuning and reinforcement learning with human feedback.

```quote
The Llama 3.2-Vision collection of multimodal large language models (LLMs) is a collection of pretrained and instruction-tuned image reasoning generative models in 11B and 90B sizes (text + images in / text out). [...] Llama 3.2-Vision is built on top of Llama 3.1 text-only model, which is an auto-regressive language model that uses an optimized transformer architecture. [...] To support image recognition tasks, the Llama 3.2-Vision model uses a separately trained vision adapter that integrates with the pre-trained Llama 3.1 language model. The adapter consists of a series of cross-attention layers that feed image encoder representations into the core LLM.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights. The official repository `meta-llama/Llama-3.2-11B-Vision` is gated, so the file was read from the public copies `alpindale/Llama-3.2-11B-Vision` and `SinclairSchneider/Llama-3.2-11B-Vision`, which agree with each other on every key the entry uses; the official file is gated and was not compared. `config` gives the official address. The keys are `text_config.hidden_size` 4,096 (the width), `text_config.intermediate_size` 14,336 (the feed-forward width), `text_config.num_hidden_layers` 40 (the blocks), `text_config.num_attention_heads` 32 and `text_config.num_key_value_heads` 8, `text_config.vocab_size` 128,256, `text_config.max_position_embeddings` 131,072, `text_config.tie_word_embeddings` false, `text_config.hidden_act` `silu` (the activation inside the [[SwiGLU]] gate), `text_config.rms_norm_eps` $10^{-5}$ (the [[RMSNorm]]), `text_config.rope_theta` 500,000 and `text_config.rope_scaling` of type `llama3` with factor 8, `text_config.cross_attention_layers` the eight layers 3, 8, 13, 18, 23, 28, 33 and 38, and the vision keys `vision_config.hidden_size` 1,280, `vision_config.num_hidden_layers` 32, `vision_config.attention_heads` 16, `vision_config.num_global_layers` 8, `vision_config.patch_size` 14, `vision_config.image_size` 448, `vision_config.intermediate_size` 5,120, `vision_config.hidden_act` `gelu`, `vision_config.intermediate_layers_indices` 3, 7, 15, 23 and 30, `vision_config.vision_output_dim` 7,680 and `image_token_index` 128,256.
- The head dimension of the self-attention layers is not a key of the configuration; the width 4,096 over 32 query heads gives 128, and the entry leaves `head-dimension` empty because no source states it. The image encoder has no head dimension key either: its width 1,280 over 16 heads gives 80.
- The parameter count 10,642,941,475 is the sum over the shapes in the safetensors index of the public copy `unsloth/Llama-3.2-11B-Vision` of the released checkpoint: 525,369,344 in the input embedding (128,264 rows for 128,256 tokens plus the image and tile tokens), 525,336,576 in the untied output layer, 8,724,486,160 in the 40 language blocks (8,388,935,680), the eight cross-attention adapter layers (335,546,384) and the final norm of the language model (4,096), 836,288,019 in the image encoder and 31,461,376 in the linear projector from the 7,680-dimensional image features to the residual stream. The card gives the count as 11B (10.6), and the entry gives the exact total.
- The configuration describes the released weights: the released language backbone has 40 blocks, and shares with the 8B model of Table 3 of [[grattafiori2024llama]] the width of 4,096, the feed-forward width of 14,336, the 32 query and 8 key-value heads, the SwiGLU activation and the RoPE base of 500,000; its layer count and its vocabulary differ from the numbers Table 3 gives for the 8B, 40 blocks where Table 3 gives 32, and 128,256 tokens where Table 3 gives 128,000. The card says the model is built on top of the Llama 3.1 text-only model. The report does not describe Llama 3.2 itself; its Section 7 describes the vision design of the experimental Llama 3-V models: an image encoder that takes features from the 4th, 8th, 16th, 24th and 31st layers and inserts 8 gated self-attention layers, and cross-attention layers between the image encoder and the language model applied after every fourth self-attention layer. The card says only that the model uses a separately trained vision adapter of cross-attention layers that feed image encoder representations into the core LLM, without naming the encoder, the placement of the layers or the features they take; the released configuration gives the placement (`text_config.cross_attention_layers`, the eight layers 3, 8, 13, 18, 23, 28, 33 and 38) and the five feature layers (`vision_config.intermediate_layers_indices`, indices 3, 7, 15, 23 and 30, zero-based), and the released encoder has 32 layers with 8 global layers (`vision_config`); the report's encoder takes the 4th, 8th, 16th, 24th and 31st layers and has 40 transformer blocks (line 1841). The report's cross-attention layers use grouped-query attention (line 1843); the released weights give the eight cross-attention layers 1,024-wide key and value projections against 4,096-wide queries, 8 key-value heads against 32 query heads, which is the grouped-query shape `text_config.num_key_value_heads` 8 gives, though no configuration key names the attention of those layers. Where the two sources say different things the entry follows the configuration, which describes the released weights, and names each source for what it says.
- The card gives no token count for pretraining, only 6B image and text pairs, so `training-tokens` is left empty and `data` records what the card states. The card states no optimizer, learning-rate schedule, batch size or training precision, so those properties are left empty; the report's Section 7.4 gives a recipe for the experimental Llama 3-V adapters, not for this model, and the entry does not take from it.
- The card describes pretrained and instruction-tuned versions of the 11B model and gives benchmarks for both; the card does not say which of the two the released weights are. The card says the tuned versions use supervised fine-tuning and reinforcement learning with human feedback; the wiki holds no entry of the `rl-algorithm` or `loss` families for either, so `post-training` is left empty and the body names the two methods. The card's table of the two models gives the 11B model the parameters 11B (10.6), text and image input, text output, the 128k context, grouped-query attention, the 6B image-text pairs and the December 2023 cutoff; the 90B model of the same collection is a separate release and is not this entry. The image encoder of the instruction-tuned copy `unsloth/Llama-3.2-11B-Vision-Instruct` has an `image_size` of 560 rather than 448, and the official instruction-tuned `config.json` is gated; the entry gives the numbers of the base configuration, which the public copies agree on.
- The card names the licence as the Llama 3.2 Community License and the release date as 25 September 2024; the licence text in the card's gate gives the same date as the version release date. The card says that for image and text applications English is the only supported language.
- The configuration gives `precision` as bfloat16 (`torch_dtype`), but the property `precision` is the precision of training, which the card does not state, so it is left empty; the card's table of training time gives the GPU hours of the four stages (147K pretraining, 98K annealing, 896 SFT and 224 RLHF H100 hours for the 11B model) without naming the precision of any of them.
- The report does not state where the normalization stands relative to each block, and neither the card nor the configuration does, so `norm-placement` is left empty. The self-attention layers of the released weights carry no `q_norm` or `k_norm` tensors, and the configuration records no query-key normalization for them, so `qk-norm` is left empty: the property is one value for the model's token mixers, and the eight cross-attention layers do carry `q_norm` and `k_norm` vectors of shape 128, a normalization of the queries and keys over the head dimension before their product in those layers.
- The model is dense: it has no mixture-of-experts layer, so `experts`, `active-experts`, `shared-experts`, `routing`, `dense-layers` and `active-parameters` are left empty. The card states no reasoning mode and names no distillation source, so `reasoning-mode` and `distilled-from` are left empty. The card does not state whether the model is trained to predict more than the next token, so `multi-token-prediction` is left empty.
- The vision encoder is not an entry of the catalogue, written or planned, and the wiki has no entry for a cross-attention adapter; the body names both. The image encoder's own architecture (the local and global layers, the patch embedding and the gated positional embeddings of the released weights) is described in the configuration only.
