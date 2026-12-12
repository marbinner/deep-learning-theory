---
type: definition
kind: object
family: trained-model
summary: "Google DeepMind's 4-billion-parameter open-weight multimodal language model, a dense decoder-only transformer with 5:1 local and global attention, on Hugging Face as google/gemma-3-4b-pt."
axis: architecture
source: "[[gemma2025gemma]]"
locator: "Sections 1, 2, 2.1 and 2.2; Table 1; Section 5.3; the model card for the data, the licence and the token counts"
# Release
developer: Google DeepMind
released:
open-weights: yes
license: Gemma Terms of Use
modalities: [text, image]
config: https://huggingface.co/google/gemma-3-4b-pt/raw/main/config.json
# Size
parameters: 4300079472
active-parameters:
layers: 34
width: 2560
ffn-width: 10240
head-dimension: 256
attention-heads: 8
key-value-heads: 4
vocabulary: 262208
context-length: 131072
tied-embeddings: yes
# Attention
token-mixer: ["[[Grouped-query attention]]", "[[Sliding-window attention]]"]
layer-pattern: "5 local : 1 global"
positional-encoding: "[[RoPE]]"
qk-norm: yes
# Feed-forward
activation: "[[GeGLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: [pre, post]
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 4e12
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "Web documents, code, mathematics and images in over 140 languages"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Gemma 3 4B** is a dense decoder-only transformer language model of 4,300,079,472 parameters, released with open weights by Google DeepMind as the second-smallest member of the Gemma 3 family and one of the models that read images. It takes text and images, each image encoded by a frozen 400M SigLIP vision encoder into 256 tokens, and returns text. Its 34 blocks use [[Grouped-query attention]] with 8 query heads and 4 key and value heads, each of width 256, and they alternate [[Sliding-window attention]] over the last 1024 positions with global attention, one global layer in every six; positions enter through [[RoPE]] with base frequency $10^6$ on the global layers and $10^4$ on the local ones, and the 4B, 12B and 27B models of the family are pretrained at 32K sequences and scaled up to the 128K-token context by a rescaling of the rotary frequencies by a factor of 8, while the 1B model stays at 32K. Each block carries [[RMSNorm]] before and after it, normalizes its queries and keys before their product ([[QK-norm]]), and the blocks are joined by [[residual connection]]s. The feed-forward block is a gated network of width 10240 whose gate is the Gaussian error linear unit ([[GeGLU]]); the input embedding and the output layer share their weights over a vocabulary of 262,208 tokens. It was pretrained on 4 trillion tokens with knowledge distillation, and the instruction-tuned variant is post-trained by knowledge distillation from a large instruction-tuned teacher and a reinforcement-learning phase built on BOND, WARM and WARP.

```quote
Gemma 3 models follow the same general decoder-only transformer architecture as previous iterations (Vaswani et al., 2017), with most architecture elements similar to the first two Gemma versions. We use a Grouped-Query Attention (GQA) (Ainslie et al., 2023) with post-norm and pre-norm with RMSNorm (Zhang and Sennrich, 2019). [...] We alternate between a local sliding window self-attention (Beltagy et al., 2020) and global self-attention (Luong et al., 2015), with a pattern of 5 local layers for every global layer, starting with a local layer as the first layer of the model. [...] Gemma 3 models support context length of 128K tokens, with the exception of the 1B model that has 32K. We increase RoPE base frequency from 10k to 1M on global self-attention layers, and keep the frequency of the local layers at 10k. [...] For simplicity, we share the vision encoder across our 4B, 12B, and 27B models, keeping it frozen during training. [...] we train on 14T tokens for Gemma 3 27B, 12T for the 12B version, 4T for the 4B, and 2T tokens for the 1B.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights: `num_hidden_layers` 34, `hidden_size` 2560, `intermediate_size` 10240, `head_dim` 256, `num_attention_heads` 8, `num_key_value_heads` 4, `vocab_size` 262,208, `max_position_embeddings` 131,072, `sliding_window` 1024, `sliding_window_pattern` 6, `rope_theta` 1,000,000, `rope_local_base_freq` 10,000, `rope_scaling` a linear rescaling by a factor of 8, and `hidden_activation` `gelu_pytorch_tanh`. The repository `google/gemma-3-4b-pt` is gated behind the Gemma licence, so the file was read from the same configuration in the ungated mirrors `unsloth/gemma-3-4b-it` and `unsloth/gemma-3-4b-pt-unsloth-bnb-4bit`, which agree on every key the entry uses, and from the subset that `mlx-community/gemma-3-4b-it-bf16` carries, which agrees with it on every key it carries; `config` gives the official address.
- The report gives the vocabulary as 256k entries in Section 2 and as 262k in Section 2.2, and the configuration of the released weights has 262,208, which is the number the entry uses. The report gives the context length as 128K tokens, which is the configuration's 131,072.
- The parameter count is the sum over the tensors of the released checkpoint, 4,300,079,472, as the safetensors metadata of the repositories `google/gemma-3-4b-pt` and `google/gemma-3-4b-it` report it. Table 1 of the report counts 417M vision-encoder, 675M embedding and 3,209M non-embedding parameters for the 4B model, whose sum is 4,301M, the same total to the table's rounding.
- The configuration has no `tie_word_embeddings` key, and the weight index of the released checkpoint lists no output matrix: the parameter count above also leaves no room for a separate one, so the entry gives `tied-embeddings` as yes, as the entry of the 1B model of the family does.
- The configuration names `gelu_pytorch_tanh` as the hidden activation, and the released weights have `gate_proj`, `up_proj` and `down_proj` in every feed-forward block, so the block is a gated linear unit with a GELU gate, which the catalogue calls [[GeGLU]].
- The released weights have four RMSNorm layers in each block, `input_layernorm`, `post_attention_layernorm`, `pre_feedforward_layernorm` and `post_feedforward_layernorm`, which the report's "post-norm and pre-norm with RMSNorm" describes; the entry gives `norm-placement` as pre and post.
- The model is dense: it has no routed experts, so `experts`, `active-experts`, `shared-experts`, `routing`, `dense-layers` and `active-parameters` are left empty.
- The local attention span agrees with the report's description of the family: the configuration sets `sliding_window` to 1024, the span the report gives in Section 1, unlike the 1B model whose released configuration narrows it to 512.
- The report does not name the teacher of the knowledge distillation, and it does not give the optimizer, the learning-rate schedule, the batch size or the training precision, so `distilled-from`, `optimizer`, `schedule`, `batch-size` and `precision` are left empty. The `torch_dtype` of the configuration, bfloat16, is the format in which the released weights are stored and not a property of the training.
- The licence, the modalities, the training tokens and the training data are those of the model card of `google/gemma-3-4b-pt`: the card gives the licence as the Gemma Terms of Use, the inputs as text and images normalized to 896 by 896 pixels and encoded to 256 tokens each, the training tokens of the 4B model as 4 trillion and the data as web documents, code, mathematics and images in over 140 languages; the report's Section 2.2 gives the same token count and describes the pre-training mix as images and text with more multilingual data.
- Neither the report nor the model card states a release date for the 4B model, so `released` is left empty. The entry is the pretrained checkpoint `google/gemma-3-4b-pt`; the instruction-tuned variant `google/gemma-3-4b-it` is a separate repository of the same model family, listed as a finetune of the pretrained checkpoint on its Hugging Face page, and `post-training` and `reasoning-mode` are left empty for the pretrained model.
