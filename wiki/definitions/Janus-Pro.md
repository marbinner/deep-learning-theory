---
type: definition
kind: object
family: trained-model
summary: "DeepSeek's open-weight autoregressive model that answers questions about an image and generates images from text, 7 billion parameters, released on Hugging Face as deepseek-ai/Janus-Pro-7B."
axis: architecture
source: "[[chen2025januspro]]"
locator: "Section 2, Section 3.1, Table 1"
# Release
developer: DeepSeek-AI
released: "2025-01"
open-weights: yes
license: "DeepSeek License Agreement"
modalities: [text, image]
config: https://huggingface.co/deepseek-ai/Janus-Pro-7B/raw/main/config.json
# Size
parameters:
active-parameters:
layers: 30
width: 4096
ffn-width: 11008
head-dimension:
attention-heads: 32
key-value-heads: 32
vocabulary: 102400
context-length: 4096
tied-embeddings: no
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern: "Multi-head attention in all 30 layers"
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
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer: "[[AdamW]]"
schedule:
batch-size: "256, 512 and 128 sequences in the three stages"
precision:
multi-token-prediction:
data: "The DeepSeek-LLM 7B base weights, then three stages of training on multimodal understanding data (about 90 million further samples, following DeepSeek-VL2), pure text data and text-to-image data, with the ratio 1:0:3, 2:3:5 and 5:1:4 in the three stages and about 72 million samples of synthetic aesthetic image data at a 1:1 ratio to real data in the second stage; the second stage stops at 270K steps"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Janus-Pro** is DeepSeek-AI's open-weight autoregressive model, released in two sizes, which the report calls 1B and 7B and whose language models Table 3 sizes as 1.5B and 7B, that both reads and writes images: it answers questions about an image it is given and it generates an image from a text prompt, with the same transformer doing both. What is particular about it is that the visual encoding is decoupled: images that enter the model for understanding are turned into features by a SigLIP encoder and mapped into the input space of the language model by an understanding adaptor, while images that leave it as generations are sequences of discrete identifiers from a vector-quantization tokenizer of codebook size 16,384 that downsamples an image by a factor of 16, mapped into the same input space by a generation adaptor and predicted by a randomly initialized image prediction head beside the language model's own head; the whole model is autoregressive, and the architecture is that of Janus, whose base language model the 7B checkpoint uses is the DeepSeek-LLM 7B. The three changes Janus-Pro makes over Janus are an optimized training strategy, expanded training data and a larger model, and the report gives, for the 7B model, the 79.2 on MMBench and the 0.80 on GenEval that it compares with Janus and with task-specific models. The 30 blocks of the released checkpoint have width 4096, pre-norm [[RMSNorm]], [[Multi-head attention]] with 32 query and 32 key-value heads, [[RoPE]] positional encoding and a [[SwiGLU]] feed-forward network, with [[Residual connection]]s around every sublayer, a vocabulary of 102,400 tokens and a context of 4,096 positions.

```quote
The core design principle of the overall architecture is to decouple visual encoding for multimodal understanding and generation. [...] We then concatenate these feature sequences to form a multimodal feature sequence, which is subsequently fed into the LLM for processing. Apart from the built-in prediction head in the LLM, we also utilize a randomly initialized prediction head for image predictions in the visual generation task. The entire model adheres to an autoregressive framework. [...] In Janus-Pro, we scaled the model up to 7B, with the hyperparameters of both the 1.5B and 7B LLMs detailed in Table 1.
```

## Remarks

- The entry is the 7B checkpoint, `deepseek-ai/Janus-Pro-7B`, which the report calls Janus-Pro-7B and which the repository of the project names by the same name; its language model is the 7B DeepSeek-LLM of Table 1 and Section 3.1, while the report's smaller Janus-Pro-1B checkpoint uses the 1.5B DeepSeek-LLM and has no entry of its own.
- The numbers of the architecture are read from the published configuration file, whose `language_config` names the language model of type `llama` with `num_hidden_layers` 30 and `vocab_size` 102400 and `max_position_embeddings` 16384. It names no width, no feed-forward width, no number of heads and no key-value count for this checkpoint, and its `max_position_embeddings` is not the context the model was trained and is used at: the report states the context window of 4096 in Table 1 and Section 3.1, and the repository's table of downloads gives 4096 for Janus-Pro-7B, so `context-length` is 4096. Where the two differ, the report is what the released weights were trained with, and it is recorded here.
- `width` 4096 and `attention-heads` 32 are stated by the report itself, in Table 1, and so are the vocabulary of 100K and the 30 layers. `ffn-width` 11008 and `key-value-heads` 32 are not stated by the report for Janus-Pro; they come from the configuration of the DeepSeek-LLM 7B base model that the released weights are built on and that the model card names, whose `hidden_size` is the 4096 of the report's Table 1, as the entry records the configuration of the released weights in the way the [[DeepSeek LLM 67B]] entry records its own. The configuration of Janus-Pro-7B gives `num_hidden_layers` 30 and `vocab_size` 102400, which agree with the report and with the base model. `head-dimension` is left empty for the same reason as in the [[DeepSeek LLM 67B]] entry: no source states the width of one head, which would be 128 for a width of 4096 among 32 heads.
- `parameters` is left empty: the report sizes the two language models as 1.5B and 7B (Table 1, Table 3), and the total number of parameters of the released checkpoint, which carries the understanding encoder, the generation tokenizer and the image head beside the language model, is stated by no source. The index of the released weights lists 14,840,868,118 bytes of tensors in bfloat16, which is not a parameter count.
- `key-value-heads` is 32 from the base model's configuration, which names `num_key_value_heads` 32, the same count as its query heads, so every layer is multi-head attention and not grouped-query attention; the Janus-Pro report states no key-value count for Janus-Pro. The DeepSeek LLM report records that the 7B model of its family uses multi-head attention where the 67B uses grouped-query attention. `tied-embeddings` is `no`: the base model's configuration names `tie_word_embeddings` false, and the index of the released weights lists the output layer `language_model.lm_head.weight` beside the input embedding `language_model.model.embed_tokens.weight`.
- `token-mixer`, `positional-encoding`, `activation`, `normalization` and `connection` are those of the DeepSeek-LLM 7B base model, which the [[DeepSeek LLM 67B]] entry records for the same family: the DeepSeek LLM report says that its micro design follows LLaMA, with a pre-norm structure and [[RMSNorm]], [[SwiGLU]] as the activation of the feed-forward network and rotary positional encoding, and that only the 67B model replaces multi-head attention by grouped-query attention. The configuration of Janus-Pro-7B names the language model of type `llama`, whose blocks are the multi-head attention block with the gated feed-forward network, and the index of the released weights names `input_layernorm` and `post_attention_layernorm` in every one of the 30 layers, one before each sublayer, as `norm-placement: pre` records, with `gate_proj`, `up_proj` and `down_proj` as the three projections of each feed-forward block. Every layer has the same token mixer, so `layer-pattern` says so in words.
- `qk-norm` is left empty: neither report nor configuration states a normalization of the queries and the keys before their product, and the index of the released weights names no such parameter.
- `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty, and `active-parameters` too: the language model is dense, with one feed-forward block in every layer and no mixture of experts, and no source describes routing.
- `optimizer` is [[AdamW]], which Table 2 of the report names for all three stages with $\beta_1 = 0.9$ and $\beta_2 = 0.95$, a weight decay of 0, gradient clipping at 1.0 and a constant learning rate, which reaches $1.0\times10^{-3}$ in the first stage, $1.0\times10^{-4}$ in the second and $4.0\times10^{-5}$ in the third. `schedule` is left empty: a constant rate with a warm-up of 600 steps in the first stage, 5000 in the second and none in the third is not a schedule the catalogue has an entry for. `batch-size` gives the three stage sizes of Table 2, 256, 512 and 128 sequences, with sequence packing during training and all data types mixed in a single step (Section 3.1).
- `precision`, `training-tokens` and `multi-token-prediction` are left empty. The report states no precision of training, and the `torch_dtype` of bfloat16 in the configuration is the format of the released weights; the DeepSeek LLM report states bf16 training with fp32 gradient accumulation for its own models, which is not a statement about this one. No source gives a number of training tokens, only the number of steps of each stage — 20K, 360K and 40K for the 7B model, the second stopped early at 270K — and their batch sizes. The report states that the entire model adheres to an autoregressive framework, and says nothing about how many identifiers it predicts at once.
- `post-training` is left empty: the third stage of the report is supervised fine-tuning, which is not an entry of the families `rl-algorithm` or `loss` that the property takes, as the [[Alpaca 7B]] and [[DeepSeek LLM 67B]] entries record for the same reason. `reasoning-mode` is left empty, as no source describes a mode in which the model reasons before it answers, and `distilled-from` is left empty: the model is trained on data and not on the outputs of another model of the catalogue, and the synthetic aesthetic prompts it is trained on come from public prompt sets that the report names without naming a model.
- `license`: the model card's metadata tags the repository `mit`, and the card's own section on the licence says that the code repository is under the MIT licence and that the use of the Janus-Pro models is subject to the DeepSeek Model License, which is the DeepSeek License Agreement of the DeepSeek-LLM repository. The entry records the licence of the weights, the DeepSeek License Agreement.
- `released` is the month of the report on arXiv, 29 January 2025, and of the release of the checkpoints, which the repository's news gives as 27 January 2025; the Hugging Face repository was created on 26 January 2025.
- The wiki has no entry of the catalogue for the SigLIP vision encoder of the understanding pathway, for the vector-quantization tokenizer of the generation pathway or for the two-layer multi-layer-perceptron adaptors that map between them, so no property names them and the paragraph above says what they are instead.