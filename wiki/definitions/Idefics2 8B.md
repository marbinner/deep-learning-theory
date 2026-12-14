---
type: definition
kind: object
family: trained-model
summary: "Hugging Face's open 8-billion-parameter vision-language model of April 2024, coupling a SigLIP-SO400M encoder and a Mistral-7B-v0.1 decoder through a perceiver resampler of 64 latent tokens per image."
axis: architecture
source: "[[laurencon2024matters]]"
locator: "Sections 3.3, 4.1, 4.2, 4.3; the configuration file of the released weights"
# Release
developer: Hugging Face
released: "2024-04"
open-weights: yes
license: Apache 2.0
modalities: [text, image]
config: https://huggingface.co/HuggingFaceM4/idefics2-8b/raw/main/config.json
# Size
parameters: 8402768112
active-parameters:
layers: 32
width: 4096
ffn-width: 14336
head-dimension: 128
attention-heads: 32
key-value-heads: 8
vocabulary: 32003
context-length: 32768
tied-embeddings: no
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern: "[[Grouped-query attention]] in all 32 layers, 32 query heads over 8 key and value heads"
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers: 32
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 2.25e11
optimizer:
schedule:
batch-size: "a global batch of 2048 in both stages of pre-training"
precision:
multi-token-prediction:
data: "Two stages. Stage 1 on OBELICS interleaved image-text documents (350 million images, 115 billion text tokens, re-filtered for opted-out content and the 5% highest-perplexity documents), image-text pairs from PMD and LAION COCO with synthetic captions, at a maximum image resolution of 384 pixels. Stage 2 adds PDF documents — 19 million OCR-IDL documents, 18 million PDFA pages and Rendered Text — at a maximum resolution of 980 pixels; OBELICS is 45% of the examples, image-text pairs 35% and PDF documents 20%. Around 2 epochs over the data, about 1.5 billion images and 225 billion text tokens."
# Post-training
post-training:
reasoning-mode: none
distilled-from:
review: draft
---

**Idefics2** is the 8-billion-parameter open vision-language model that Hugging Face trained and released in base, instructed and chat versions under the Apache 2.0 licence, the instructed checkpoint's weights appearing on 2024-04-10: it reads an image and text and writes text, and its weights are public. The model couples two unimodal backbones — the [[SigLIP So400m|SigLIP-SO400M]] vision encoder and the Mistral-7B-v0.1 language model — and joins them the way the report's ablations favour: the encoder's hidden states pass a [[Multi-head attention]] perceiver resampler that pools them into 64 latent tokens per image, which enter the language model's own sequence of tokens rather than a cross-attention stream. The language backbone is the decoder of Mistral-7B-v0.1: 32 layers of width 4096, [[Grouped-query attention]] with 32 query heads over 8 key and value heads, [[RoPE]] positional encoding, pre-norm [[RMSNorm]], [[Residual connection]]s, and [[SwiGLU]] feed-forward blocks of width 14336; the released configuration extends its vocabulary of 32,000 to 32,003 with the tokens `<fake_token_around_image>`, `<image>` and `<end_of_utterance>`. Pre-training runs in two stages — interleaved documents, captions and image-text pairs first, PDF documents added at a higher resolution — for about 2 epochs, some 1.5 billion images and 225 billion text tokens, at a learning rate of $10^{-4}$ and a global batch of 2,048. Instruction fine-tuning uses DoRA — a variant of LoRA — with NEFTune noise on The Cauldron's 50 vision-language datasets plus text-only datasets, and a final short fine-tune on LLaVA-Conv and ShareGPT4V gives the chatty version.

```quote
Learning from these insights, we train Idefics2, a foundational VLM with 8 billion parameters. Idefics2 achieves state-of-the-art performance in its size category on various benchmarks while being more efficient at inference, for both the base and the fine-tuned version.
```

## Remarks

- The entry is the instructed checkpoint `HuggingFaceM4/idefics2-8b` that the hub's plan line names; the report releases the base, instructed and chat versions of Idefics2, and the model card lists the three repositories `idefics2-8b-base`, `idefics2-8b` and `idefics2-8b-chatty`, the chatty one being the instructed one further fine-tuned on long conversations.
- The report states the two backbones by name and gives none of the decoder's numbers: they are read from the configuration file of the released weights, whose `text_config` names `model_type: mistral`, and from the safetensors of the release, which hold an embedding matrix of 32,003 rows of 4,096, query projections of 4,096 rows and key and value projections of 1,024 rows, so 32 query heads over 8 key and value heads of dimension 128. The `head-dimension` 128 is the width over the query heads, as the [[Mistral 7B]] entry records it for the backbone this model is initialized from. `context-length` is the `max_position_embeddings` 32768 that the configuration names for the text backbone. The numbers of the SigLIP encoder — 27 layers of width 1152 with 14-pixel patches, the `vision_config` of the configuration — belong to a separate stack of blocks and are not counted in `layers` or `width`.
- The vocabulary is the `vocab_size` 32,003 that the released configuration names and that the safetensors of the release confirm in the shape of the embedding matrix; the tokenizer adds the three tokens `<fake_token_around_image>`, `<image>` and `<end_of_utterance>` to the 32,000 of the Mistral tokenizer. The base checkpoint's configuration names 32,002, without `<end_of_utterance>`.
- `parameters` is the count the repository's safetensors metadata reports for the instructed weights, 8,402,768,112 in float32; the report calls the model an 8-billion-parameter vision-language model. `active-parameters` is left empty: the model is dense. `dense-layers` is 32, every layer of the decoder holding one dense feed-forward block.
- `released` is the month of the release of the weights: the repository `HuggingFaceM4/idefics2-8b` was created on 2024-04-09, but its first commit carries only a `.gitattributes` and a 28-byte README, and the weights arrived the next day, in the commit of 2024-04-10 titled `idefics2-8b`; the model card notes that "As of April 18th, 2024, Idefics2 is part of the `4.40.0` Transformers pypi release". The report itself first appeared on arXiv on 2024-05-03.
- `open-weights` is yes: the repository tags itself `apache-2.0` and the report releases the model "as resources for the VLM community along with the data created to train the model".
- `training-tokens` is the 225 billion text tokens that Section 4.1 gives for the around 2 epochs of pre-training; the report gives no token count for the image side beyond "approximately 1.5 billion images".
- `batch-size` is the global batch of 2,048 that Section 4.1 states for both stages of pre-training, the first at a maximum image resolution of 384 pixels and the second at 980 with gradient accumulation; the report gives no per-device batch.
- `optimizer`, `schedule` and `precision` are left empty: the report states the learning rate of $10^{-4}$ and nothing else of the optimization — no optimizer name, no schedule, no format of the arithmetic. The `torch_dtype` `float32` of the configuration is the storage format of the released weights, not a statement about training.
- `post-training` is left empty: the report's instruction fine-tuning is supervised fine-tuning on data with DoRA, which is not an entry of the families `rl-algorithm` or `loss` that the property takes, as the [[Alpaca 7B]] and [[Janus-Pro]] entries record for the same reason. `reasoning-mode` is none: nothing in the report or the card describes a mode in which the model reasons at length before answering. `distilled-from` is left empty: the model is trained on data and not on the outputs of another model of the catalogue.
- The wiki holds no entry of the catalogue for the perceiver resampler that pools the visual tokens, for the SigLIP-SO400M encoder, for the DoRA fine-tuning or for the NEFTune noise, and none of the four can be named by a property; the paragraph and these remarks name them instead, as the [[PaliGemma]] and [[DeepSeek-VL2]] entries do for the parts they have no entry for. This is a statement about the catalogue and not a claim of the report.