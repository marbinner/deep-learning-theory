---
type: definition
kind: object
family: trained-model
summary: "Alibaba's Qwen team's 72-billion-parameter open-weight vision-language model of January 2025, a Qwen2.5 language model with a 32-layer windowed-attention vision encoder, released as Qwen/Qwen2.5-VL-72B-Instruct."
axis: architecture
source: "[[qwen2025qwen25vl]]"
locator: "Section 2.1; Table 1"
# Release
developer: "Alibaba's Qwen team"
released: "2025-01"
open-weights: true
license: Qwen
modalities: [text, image, video]
config: https://huggingface.co/Qwen/Qwen2.5-VL-72B-Instruct/raw/main/config.json
# Size
parameters: 73410777344
active-parameters:
layers: 80
width: 8192
ffn-width: 29568
head-dimension: 128
attention-heads: 64
key-value-heads: 8
vocabulary: 151665
context-length: 128000
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding:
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
training-tokens: 4.1e12
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "Cleaned web data and synthetic data: image captions, interleaved image-text data, OCR data, visual knowledge, multimodal academic questions, localization data, document parsing data, video descriptions, video localization and agent interaction data, with the vision transformer trained from scratch on DataComp and in-house datasets"
# Post-training
post-training: "[[Direct preference optimization]]"
reasoning-mode:
distilled-from:
review: draft
---

**Qwen2.5-VL-72B** is the 72-billion-parameter member of Alibaba's Qwen2.5-VL series of vision-language models, released with open weights as the instruction-tuned checkpoint `Qwen/Qwen2.5-VL-72B-Instruct`. It reads images, video and text and writes text, and consists of three parts: a Qwen2.5 language model initialized from pretrained weights, with 80 blocks of width 8,192, 64 query heads sharing 8 key and value heads in [[Grouped-query attention]], a [[SwiGLU]] feed-forward block of width 29,568 and [[RMSNorm]]; a vision transformer trained from scratch with 32 layers of width 1,280, 16 heads, a feed-forward width of 3,456 and 14-pixel patches, which uses window attention of at most 112 by 112 pixels in all but four full-attention layers and 2D rotary position embeddings; and a two-layer perceptron that groups four adjacent patch features into one token before they enter the language model. What is particular to the series is its treatment of space and time: images keep their native resolution and become token sequences of varying length, coordinates are the image's own pixel dimensions rather than normalized ones, the frame rate is sampled dynamically, and the temporal component of the multimodal rotary position embedding is aligned with absolute time, so that an event in a video can be localized to the second. It is pretrained on 4.1 trillion tokens and post-trained by supervised fine-tuning on about 2 million entries and then by [[Direct preference optimization]], with the vision transformer frozen.

```quote
The overall model architecture of Qwen2.5-VL consists of three components: [...] Large Language Model: The Qwen2.5-VL series adopts large language models as its foundational component. The model is initialized with pre-trained weights from the Qwen2.5 LLM. [...] Vision Encoder: The vision encoder of Qwen2.5-VL employs a redesigned Vision Transformer (ViT) architecture. Structurally, we incorporate 2D-RoPE and window attention to support native input resolutions while accelerating the computation of the entire visual encoder. [...] MLP-based Vision-Language Merger: To address the efficiency challenges posed by long sequences of image features, we adopt a simple yet effective approach to compress the feature sequences before feeding them into the large language model (LLM). Specifically, instead of directly using the raw patch features extracted by the Vision Transformer (ViT), we first group spatially adjacent sets of four patch features. These grouped features are then concatenated and passed through a two-layer multi-layer perceptron (MLP) to project them into a dimension that aligns with the text embeddings used in the LLM.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, whose address is in `config`. The language model keys are `hidden_size` 8192 (the width), `num_hidden_layers` 80 (the blocks), `num_attention_heads` 64, `num_key_value_heads` 8, `intermediate_size` 29568 (the feed-forward width), `vocab_size` 152064, `max_position_embeddings` 128000, `tie_word_embeddings` false, `hidden_act` `silu` (the activation inside the [[SwiGLU]] gate), `rms_norm_eps` $10^{-6}$ (the [[RMSNorm]]), `rope_theta` 1,000,000 and `rope_scaling` of type `mrope` with `mrope_section` [16, 24, 24]. They agree with Table 1 of the report on the depth, the width, the key and value heads, the head size, the feed-forward width and the untied embeddings.
- The vision encoder of the released weights has `vision_config.depth` 32, `hidden_size` 1280, `num_heads` 16, `intermediate_size` 3456, `patch_size` 14, `spatial_merge_size` 2, `window_size` 112 and `fullatt_block_indexes` [7, 15, 23, 31], which agrees with Table 1 and Section 2.1.1 of the report.
- The configuration has no key for the dimension of one attention head; Table 1 gives a head size of 128, and the width 8,192 over 64 query heads gives the same. Neither Table 1 nor the configuration names the attention scheme; the 64 query heads and 8 key and value heads are [[Grouped-query attention]], in which eight query heads share each key and value head.
- The report calls the model a 72B model and Table 1 gives only that label. The [[qwenvisioncard|model card]] of the released weights gives 73B parameters, and the safetensors metadata of the released bfloat16 checkpoint gives 73,410,777,344 in all, the sum of the shapes of its tensors; the entry takes the exact total, which includes the vision encoder and the merger. The configuration has no expert keys and the report describes one feed-forward block per layer, so every parameter acts on a token and `active-parameters` is left empty.
- The report gives a vocabulary of 151,646 tokens (Table 1), and the configuration's `vocab_size` is 152,064, the number of rows of the padded embedding matrix. The tokenizer of the released weights has 151,665 tokens: 151,643 regular tokens and 22 added tokens whose ids run from 151,643 to 151,664 (`tokenizer_config.json`). The entry takes the tokenizer count, as the entry for [[Qwen2.5-72B]] does.
- The report gives no context length. The configuration's `max_position_embeddings` is 128,000, the tokenizer's `model_max_length` is 131,072, and the [[qwenvisioncard|model card]] says that the current configuration is set for 32,768 tokens and that YaRN is used beyond 32,768. The entry takes the configuration's 128,000 positions and records the other two numbers here.
- The report gives no release date. The citation block of the [[qwenvisioncard|model card]] gives January 2025, and its metadata gives the licence as `license_name: qwen`.
- The model takes text, images and video as input and returns text (Section 2.1; the model card). The report names no routed or shared experts and no routing, and the configuration has no such keys, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty.
- The report gives the activation and the normalization of the vision encoder as SwiGLU and RMSNorm (Section 2.1.1), and the model card says the vision transformer was aligned with the structure of the Qwen2.5 language model in adopting them; the language model is initialized from Qwen2.5, whose entry records [[SwiGLU]] and [[RMSNorm]]. The report states no placement of the normalization relative to each block and names no residual connection, so `norm-placement` and `connection` are left empty rather than inferred.
- The language model uses a multimodal rotary position embedding whose temporal component is aligned with absolute time, and the vision encoder uses a 2D rotary position embedding (Sections 2.1 and 2.1.1). The wiki has no entry for either, and [[RoPE]] is the one-dimensional rotary embedding that the report says it modified, so `positional-encoding` is left empty.
- The configuration records no normalization of queries and keys, and no source states one, so `qk-norm` is left empty. All 80 language-model layers use the same attention, so `layer-pattern` is left empty.
- The report gives the pretraining corpus as 4.1 trillion tokens in three stages of 1.5, 2 and 0.6 trillion (Table 1; Table 2), and describes the data in Section 2.2.1; `training-tokens` and `data` record those. It gives no optimizer, learning-rate schedule, batch size or numerical precision of pretraining: the sequence lengths of 8,192 and 32,768 are not batch sizes, so `optimizer`, `schedule`, `batch-size` and `precision` are left empty. It does not state whether the model is trained to predict more than the next token, so `multi-token-prediction` is left empty.
- The released checkpoint is the instruction-tuned model, which the model card describes as the 72B model of the series. Its post-training is supervised fine-tuning on about 2 million instruction entries followed by [[Direct preference optimization]], with the vision transformer frozen (Sections 2.3 and 2.3.4). The wiki has no entry for supervised fine-tuning as a method of post-training, so `post-training` names only the direct preference optimization and the body names the fine-tuning. The report uses rejection sampling on chain-of-thought data to build the fine-tuning set (Section 2.3.3) but describes no reasoning mode of the released model, so `reasoning-mode` is left empty, and it names no model that this one distils, so `distilled-from` is left empty.
