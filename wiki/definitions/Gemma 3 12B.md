---
type: definition
kind: object
family: trained-model
summary: "Google DeepMind's 12-billion-parameter open-weight multimodal model, the middle member of the Gemma 3 family: a decoder-only transformer with 5:1 local and global attention."
axis: architecture
source: "[[gemma2025gemma]]"
locator: "Sections 1, 2, 2.1 and 2.2; Table 1; the model card for the data and the licence"
# Release
developer: Google DeepMind
released:
open-weights: yes
license: Gemma Terms of Use
modalities: [text, image]
config: https://huggingface.co/google/gemma-3-12b-pt/raw/main/config.json
# Size
parameters: 12187325040
active-parameters:
layers: 48
width: 3840
ffn-width: 15360
head-dimension: 256
attention-heads: 16
key-value-heads: 8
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
training-tokens: 1.2e13
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "Web documents, code, mathematics and images; text in over 140 languages"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Gemma 3 12B** is a multimodal decoder-only Transformer of 12,187,325,040 parameters, released with open weights by Google DeepMind as the middle member of the Gemma 3 family. It takes text and images, each image encoded by the 400M SigLIP vision encoder that the 4B, 12B and 27B models share and keep frozen, into 256 tokens, and returns text. Its 48 blocks have width 3840 and feed-forward blocks of width 15360, with 16 query heads and 8 key and value heads of width 256, so that two query heads share each key and value head ([[Grouped-query attention]]). Five blocks in every six use [[Sliding-window attention]] over the last 1024 positions and the sixth attends over the whole 131,072-token context, which was extended from 32,768 tokens at the end of pre-training by rescaling [[RoPE]] with a factor of 8; positions enter with a base frequency of $10^6$ on the global layers and $10^4$ on the local ones. Each block holds a gated feed-forward network whose gate is the Gaussian error linear unit ([[GeGLU]]), under [[RMSNorm]] before and after both sub-blocks, with [[QK-norm]] on the queries and keys, and the blocks are joined by [[Residual connection]]s. It was pretrained on 12 trillion tokens with [[Knowledge distillation|knowledge distillation]] from a teacher that the report does not name, and the instruction-tuned variant is post-trained by distillation from a large instruction-tuned teacher and a reinforcement-learning phase built on BOND, WARM and WARP.

```quote
Gemma 3 models follow the same general decoder-only transformer architecture as previous iterations (Vaswani et al., 2017), with most architecture elements similar to the first two Gemma versions. We use a Grouped-Query Attention (GQA) (Ainslie et al., 2023) with post-norm and pre-norm with RMSNorm (Zhang and Sennrich, 2019). Inspired by Dehghani et al. (2023), Wortsman et al. (2023) and Chameleon Team (2024), we replace the soft-capping of Gemma 2 with QK-norm. [...] We alternate between a local sliding window self-attention (Beltagy et al., 2020) and global self-attention (Luong et al., 2015), with a pattern of 5 local layers for every global layer, starting with a local layer as the first layer of the model. [...] we train on 14T tokens for Gemma 3 27B, 12T for the 12B version, 4T for the 4B, and 2T tokens for the 1B.
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights: `num_hidden_layers` 48, `hidden_size` 3840, `intermediate_size` 15360, `head_dim` 256, `num_attention_heads` 16, `num_key_value_heads` 8, `vocab_size` 262208, `max_position_embeddings` 131072, `sliding_window` 1024, `sliding_window_pattern` 6, `rope_theta` 1000000, `rope_local_base_freq` 10000 and `hidden_activation` `gelu_pytorch_tanh`. The repository `google/gemma-3-12b-pt` is gated behind the Gemma licence, so the file was read from the same configuration in the ungated mirrors `unsloth/gemma-3-12b-pt` and `unsloth/gemma-3-12b-it`, which agree on every key the entry uses; `config` gives the official address. The configuration of `mlx-community/gemma-3-12b-it-4bit` carries a subset of those keys and agrees with it on every one it carries.
- The report gives the vocabulary as 256k entries in Section 2 and as 262k in Section 2.2, and the configuration of the released weights has 262,208, which is the number the entry uses. It gives the context length as 128K tokens, which is the configuration's 131,072.
- The report does not name the activation of the feed-forward blocks; the configuration's `hidden_activation` is `gelu_pytorch_tanh`, and the released weights have `gate_proj`, `up_proj` and `down_proj` in every feed-forward block, so the block is a gated linear unit with a GELU gate, which the catalogue calls [[GeGLU]].
- The parameter count is the sum over the tensors of the released checkpoint, 12,187,325,040, as the safetensors metadata of the ungated mirror `unsloth/gemma-3-12b-pt` reports it; the official repository is gated, and its own metadata could not be read. Table 1 of the report gives 417M vision-encoder, 1,012M embedding and 10,759M non-embedding parameters, which agree with it to the report's rounding.
- The safetensors index of the ungated mirror has no `lm_head` tensor, and the implementation `Gemma3ForCausalLM` ties `lm_head.weight` to the input embedding, so `tied-embeddings` is yes.
- The vision encoder is the 400M SigLIP encoder shared by the 4B, 12B and 27B models and frozen during training (Section 2.1). The report does not name the form of the residual connection, but the blocks follow the decoder-only transformer of Vaswani et al. (2017) and the released implementation adds the output of each sub-block to the residual stream, which is the [[Residual connection]] the entry gives.
- The licence, the modalities and the training data are those of the [model card](https://huggingface.co/google/gemma-3-12b-pt), not of the report: the card gives the licence as the Gemma Terms of Use, the inputs as text and images, and the pre-training data as web documents, code, mathematics and images in over 140 languages. The report says of the data that the increase in tokens "accounts for the mix of images and text used during pre-training" and that the amount of multilingual data is increased (Section 2.2).
- The report does not state the optimizer, the learning-rate schedule, the batch size or the training precision of pre-training, so those properties are left empty; it says only that the optimizer state is sharded with ZeRO-3 (Section 2.4). It also does not name the teacher of the knowledge distillation, so `distilled-from` is left empty. The entry is the pretrained checkpoint `google/gemma-3-12b-pt`; the instruction-tuned variant is released separately, and `post-training` and `reasoning-mode` are left empty for the pretrained model.
- Neither the report nor the model card states a release date for the 12B model, so `released` is left empty. The released checkpoint has no expert tensors, so the model is dense and `experts`, `active-experts`, `shared-experts`, `routing`, `dense-layers` and `active-parameters` are left empty.
