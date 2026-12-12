---
type: definition
kind: object
family: trained-model
summary: "Google DeepMind's 1-billion-parameter open-weight text-only language model, the smallest of the Gemma 3 family, on Hugging Face as google/gemma-3-1b-pt."
axis: architecture
source: "[[gemma2025gemma]]"
locator: "Sections 1, 2, 2.2 and 5.3; Table 1; the model card for the data and the licence"
# Release
developer: Google DeepMind
released:
open-weights: yes
license: Gemma Terms of Use
modalities: text
config: https://huggingface.co/google/gemma-3-1b-pt/raw/main/config.json
# Size
parameters: 999885952
active-parameters:
layers: 26
width: 1152
ffn-width: 6912
head-dimension: 256
attention-heads: 4
key-value-heads: 1
vocabulary: 262144
context-length: 32768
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
training-tokens: 2e12
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "Web documents, code and mathematics, in over 140 languages"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Gemma 3 1B** is a dense decoder-only Transformer language model of 999,885,952 parameters, released with open weights by Google DeepMind as the smallest member of the Gemma 3 family and the only one without a vision encoder. It has 26 blocks of width 1152, each with [[Grouped-query attention]]: four query heads and one key and value head, each of width 256, so that all query heads share a single key and value head, the one-group case that is [[Multi-query attention]]. Five blocks in every six use [[Sliding-window attention]] over the last 512 positions, the span of the released 1B configuration (the report describes the family's span as 1024 tokens, Section 1 and Figure 6), and the sixth attends over the whole 32,768-token context; positions enter through [[RoPE]] with a base frequency of $10^6$ on the global layers and $10^4$ on the local ones. Each block holds a gated feed-forward network of width 6912 whose gate is the Gaussian error linear unit ([[GeGLU]]), under [[RMSNorm]] before and after both sub-blocks, with [[QK-norm]] on the queries and keys, and the blocks are joined by [[residual connection]]s. The input embedding and the output layer share their weights over a vocabulary of 262,144 tokens. It was pretrained on 2 trillion tokens with knowledge distillation, which the report applies to every Gemma 3 model.

```quote
Gemma 3 models follow the same general decoder-only transformer architecture as previous iterations (Vaswani et al., 2017), with most architecture elements similar to the first two Gemma versions. We use a Grouped-Query Attention (GQA) (Ainslie et al., 2023) with post-norm and pre-norm with RMSNorm (Zhang and Sennrich, 2019). [...] We alternate between a local sliding window self-attention (Beltagy et al., 2020) and global self-attention (Luong et al., 2015), with a pattern of 5 local layers for every global layer, starting with a local layer as the first layer of the model. [...] Gemma 3 models support context length of 128K tokens, with the exception of the 1B model that has 32K. We increase RoPE base frequency from 10k to 1M on global self-attention layers, and keep the frequency of the local layers at 10k. [...] we train on 14T tokens for Gemma 3 27B, 12T for the 12B version, 4T for the 4B, and 2T tokens for the 1B.
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights: `num_hidden_layers` 26, `hidden_size` 1152, `intermediate_size` 6912, `head_dim` 256, `num_attention_heads` 4, `num_key_value_heads` 1, `vocab_size` 262,144, `max_position_embeddings` 32,768, `sliding_window` 512, `sliding_window_pattern` 6, `rope_theta` 1,000,000, `rope_local_base_freq` 10,000 and `hidden_activation` `gelu_pytorch_tanh`. The repository `google/gemma-3-1b-pt` is gated behind the Gemma licence, so the file was read from the same configuration in the ungated mirrors `unsloth/gemma-3-1b-it`, `unsloth/gemma-3-1b-pt-unsloth-bnb-4bit` and `mlx-community/gemma-3-1b-it-4bit`, which agree on every key the entry uses; `config` gives the official address.
- The 1B model is the exception in its family in two numbers. The report gives the context of the family as 128K tokens and says that the 1B model has 32K, which is the `max_position_embeddings` of the configuration. The report describes the local attention span as 1024 tokens in Section 1 and Figure 6, while the configuration of the released 1B weights sets `sliding_window` to 512; the entry follows the configuration.
- The report gives the vocabulary as 256k entries in Section 2 and as 262k in Section 2.2, and the configuration of the released weights has 262,144, which is the number the entry uses.
- The parameter count is the sum over the tensors of the released checkpoint, 999,885,952, as the safetensors metadata of the repository reports it. It agrees with Table 1 of the report, which counts 302M embedding and 698M non-embedding parameters for the 1B model, and with the configuration: 262,144 $\times$ 1,152 embedding parameters, 26 blocks of three feed-forward projections of 1,152 $\times$ 6,912, four attention projections, four RMSNorm vectors and two query-key norm vectors, and a final RMSNorm of 1,152.
- The configuration has no `tie_word_embeddings` key, and the released implementation `Gemma3ForCausalLM` ties `lm_head.weight` to `model.embed_tokens.weight` in `_tied_weights_keys`; the parameter count above also leaves no room for a separate output matrix, so the entry gives `tied-embeddings` as yes.
- The configuration names `gelu_pytorch_tanh` as the hidden activation, and the released weights have `gate_proj`, `up_proj` and `down_proj` in every feed-forward block, so the block is a gated linear unit with a GELU gate, which the catalogue calls [[GeGLU]].
- The released weights have four RMSNorm layers in each block, `input_layernorm`, `post_attention_layernorm`, `pre_feedforward_layernorm` and `post_feedforward_layernorm`, which the report's "post-norm and pre-norm with RMSNorm" describes; the entry gives `norm-placement` as pre and post.
- The model is dense: it has no routed experts, so `experts`, `active-experts`, `shared-experts`, `routing`, `dense-layers` and `active-parameters` are left empty.
- The report does not name the teacher of the knowledge distillation, and it does not give the optimizer, the learning-rate schedule, the batch size or the training precision, so `distilled-from`, `optimizer`, `schedule`, `batch-size` and `precision` are left empty. The `torch_dtype` of the configuration, bfloat16, is the format in which the released weights are stored and not a property of the training.
- The licence, the modalities and the training data are those of the model card of `google/gemma-3-1b-pt`: the card gives the licence as the Gemma Terms of Use and lists web documents, code, mathematics and images in over 140 languages for the family. The 1B model has no vision encoder, so `modalities` is text alone and `data` names the text sources; Table 1 of the report gives the 1B model 0 vision-encoder parameters and Section 1 says that most models of the family, not all, use the SigLIP encoder.
- Neither the report nor the model card states a release date for the 1B model, so `released` is left empty. The entry is the pretrained checkpoint `google/gemma-3-1b-pt`; the instruction-tuned variant is released separately, and `post-training` and `reasoning-mode` are left empty for the pretrained model.
