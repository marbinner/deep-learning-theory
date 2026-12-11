---
type: definition
kind: object
family: trained-model
summary: "Google DeepMind's 27-billion-parameter open-weight multimodal model, the largest of the Gemma 3 family: a dense decoder-only transformer with 5:1 local and global attention."
axis: architecture
source: "[[gemma2025gemma]]"
locator: "Section 2"
# Release
developer: Google DeepMind
released:
open-weights: true
license: Gemma Terms of Use
modalities: [text, image]
config: https://huggingface.co/google/gemma-3-27b-pt/raw/main/config.json
# Size
parameters: 27432406640
active-parameters:
layers: 62
width: 5376
ffn-width: 21504
head-dimension: 128
attention-heads: 32
key-value-heads: 16
vocabulary: 262208
context-length: 131072
tied-embeddings:
# Attention
token-mixer: ["[[Grouped-query attention]]", "[[Sliding-window attention]]"]
layer-pattern: "5 local : 1 global"
positional-encoding: "[[RoPE]]"
qk-norm: true
# Feed-forward
activation: "[[GELU]]"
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
training-tokens: 1.4e13
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: Web documents, code, mathematics and images in over 140 languages
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Gemma 3 27B** is a dense decoder-only transformer language model of 27 billion parameters, released with open weights by Google DeepMind as the largest member of the Gemma 3 family. It takes text and images, each image encoded by a frozen 400M SigLIP encoder into 256 tokens, and returns text. Its 62 blocks use [[grouped-query attention]] with 32 query heads and 16 key and value heads of width 128, and they alternate [[sliding-window attention]] over the last 1024 positions with global attention, one global layer in every six; positions enter through [[RoPE]] with base frequency $10^6$ on the global layers and $10^4$ on the local ones. Each block carries [[RMSNorm]] before and after it, normalizes its queries and keys before their product ([[QK-norm]]), and the blocks are joined by [[residual connection]]s. The feed-forward width is 21504, the vocabulary 262208 tokens and the context 131072 tokens. It was pretrained on 14 trillion tokens with knowledge distillation, and the instruction-tuned variant is post-trained by distillation from a large instruction-tuned teacher and a reinforcement-learning phase built on BOND, WARM and WARP; supervised fine-tuning and RLHF are also used to steer fine-tuned models away from undesirable behaviour.

```quote
Gemma 3 models follow the same general decoder-only transformer architecture as previous iterations (Vaswani et al., 2017), with most architecture elements similar to the first two Gemma versions.
We use a Grouped-Query Attention (GQA) (Ainslie et al., 2023) with post-norm and pre-norm with RMSNorm (Zhang and Sennrich, 2019).
Inspired by Dehghani et al. (2023), Wortsman et al. (2023) and Chameleon Team (2024), we replace the soft-capping of Gemma 2 with QK-norm.
[...]
We alternate between a local sliding window self-attention (Beltagy et al., 2020) and global self-attention (Luong et al., 2015), with a pattern of 5 local layers for every global layer, starting with a local layer as the first layer of the model.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights: `num_hidden_layers`, `hidden_size`, `intermediate_size`, `head_dim`, `num_attention_heads`, `num_key_value_heads`, `vocab_size`, `max_position_embeddings`, `sliding_window`, `sliding_window_pattern`, `rope_theta`, `rope_local_base_freq` and `hidden_activation`. The repository is gated behind the Gemma licence, so the file was read from the configuration that the ungated repository `unsloth/gemma-3-27b-it` carries, which has every key the entry uses. The configuration of `mlx-community/gemma-3-27b-it-bf16` carries a subset of those keys and agrees with it on every one it carries.
- The report gives the vocabulary as 256k entries in Section 2 and as 262k in Section 2.2, and the configuration of the released weights has 262,208, which is the number the entry uses. It gives the context length as 128K tokens, which is the configuration's 131,072.
- The report does not name the activation of the feed-forward blocks; the configuration's `hidden_activation` is `gelu_pytorch_tanh`, the hyperbolic-tangent approximation of the [[GELU]], which is the activation the entry gives.
- The licence, the modalities and the training data are those of the model card of `google/gemma-3-27b-pt`, not of the report: the card gives the licence as the Gemma Terms of Use, the inputs as text and images, and the pre-training data as web documents, code, mathematics and images in over 140 languages. The report says of the data only that the increase in tokens "accounts for the mix of images and text used during pre-training" and that the amount of multilingual data is increased (Section 2.2).
- The parameter count is the sum over the tensors of the released checkpoint, 27,432,406,640, as the safetensors metadata of the repository reports it. Table 1 of the report gives 25,600M non-embedding, 1,416M embedding and 417M vision-encoder parameters, which agree with it to the report's rounding.
- The report does not state the optimizer, the learning-rate schedule, the batch size or the training precision of pre-training, and it does not say whether the input and output embeddings are tied, so those properties are left empty.
