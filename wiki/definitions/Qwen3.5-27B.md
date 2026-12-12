---
type: definition
kind: object
family: trained-model
summary: "Alibaba's Qwen team's open-weight 27-billion-parameter multimodal model of February 2026, a causal language model whose 64 blocks alternate Gated DeltaNet linear attention with Gated Attention."
axis: architecture
source: "[[Qwen3.5-27B model card]]"
locator: "Model Overview"
# Release
developer: "Alibaba's Qwen team"
released: "2026-02"
open-weights: yes
license: "Apache 2.0"
modalities: [text, image, video]
config: https://huggingface.co/Qwen/Qwen3.5-27B/raw/main/config.json
# Size
parameters: 2.7e10
active-parameters:
layers: 64
width: 5120
ffn-width: 17408
head-dimension: 256
attention-heads: 24
key-value-heads: 4
vocabulary: 248077
context-length: 262144
tied-embeddings: false
# Attention
token-mixer:
layer-pattern: "3 Gated DeltaNet : 1 Gated Attention"
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[SiLU]]"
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
multi-token-prediction: true
data:
# Post-training
post-training:
reasoning-mode: switchable
distilled-from:
built-from: "[[Gated DeltaNet]]"
review: draft
---

**Qwen3.5-27B** is Alibaba's Qwen team's open-weight, natively multimodal causal language model of February 2026, released under the Apache 2.0 licence with a vision encoder. It has 27 billion parameters, a hidden dimension of 5,120 and 64 blocks arranged as sixteen repeats of three Gated DeltaNet linear-attention layers followed by one [[Gated attention|Gated Attention]] layer, and every block has a feed-forward network of intermediate dimension 17,408. The Gated DeltaNet layers carry 48 value heads and 16 query-key heads of dimension 128, the Gated Attention layers 24 query heads and 4 key-value heads of dimension 256, and rotary position embeddings of dimension 64. Its tokenizer has 248,077 tokens (248,044 base and 33 added), its token embedding and output are padded to 248,320, its context is 262,144 tokens natively and extends to 1,010,000, and it is trained with multi-token prediction. It is pre-trained and then post-trained, takes text, images and video and returns text, and thinks before it answers by default, with a direct response available through the API parameters.

```quote
- Type: Causal Language Model with Vision Encoder
- Training Stage: Pre-training & Post-training
- Language Model
    - Number of Parameters: 27B
    - Hidden Dimension: 5120
    - Token Embedding: 248320 (Padded)
    - Number of Layers: 64
    - Hidden Layout: 16 × (3 × (Gated DeltaNet → FFN) → 1 × (Gated Attention → FFN))
    - Gated DeltaNet:
        - Number of Linear Attention Heads: 48 for V and 16 for QK
        - Head Dimension: 128
    - Gated Attention:
        - Number of Attention Heads: 24 for Q and 4 for KV
        - Head Dimension: 256
        - Rotary Position Embedding Dimension: 64
    - Feed Forward Network:
        - Intermediate Dimension: 17408
    - LM Output: 248320 (Padded)
    - MTP: trained with multi-steps  
- Context Length: 262,144 natively and extensible up to 1,010,000 tokens.
```

## Remarks

- The architectural numbers are those of the configuration of the released weights. Its `text_config` gives a hidden size of 5,120, 64 hidden layers, an intermediate size of 17,408, 24 attention heads, 4 key-value heads, a head dimension of 256, a vocabulary of 248,320, a maximum of 262,144 positions, `hidden_act: "silu"`, `rms_norm_eps: 1e-06`, `attn_output_gate: true`, `full_attention_interval: 4`, a `layer_types` list of three linear-attention layers followed by one full-attention layer, `mtp_num_hidden_layers: 1`, and linear-attention heads of 16 query-key heads of dimension 128 and 48 value heads of dimension 128; the top-level `tie_word_embeddings` is false. The model card agrees with all of these numbers; the configuration is used for `tied-embeddings`, `activation` and `normalization`, which the card does not name.
- The configuration's `rope_parameters` set `partial_rotary_factor` to 0.25, so the rotary dimension is 64 of the 256-dimensional head, with `rope_theta` of 10,000,000 and an interleaved multimodal section of 11, 11 and 10; the card calls the encoding rotary.
- The configuration's `vision_config` gives a 27-block vision encoder of hidden size 1,152, 16 heads, patch size 16 and spatial merge 2. No property of the family records the vision encoder, and `parameters` follows the card's 27B for the language model; the Hub page's 28B of tensors includes this encoder.
- `activation` is [[SiLU]], the function that the configuration's `hidden_act` names. The configuration does not record whether the feed-forward block is gated, so the entry names the activation itself and not a gated unit.
- The card rounds the parameter count to 27B, and `parameters` gives 2.7e10 as that rounded figure. The card does not give the exact total of the released safetensors; the Hub page reports 28B of tensors, which includes the vision encoder. `active-parameters` is left empty because the card states no count of parameters that act on one token.
- `vocabulary` gives 248,077: the tokenizer's `vocab.json` has 248,044 base tokens and its `tokenizer_config.json` adds 33 special and tool tokens. The embedding and LM output are padded to 248,320, which the card gives as "Token Embedding: 248320 (Padded)" and "LM Output: 248320 (Padded)" and the configuration as `vocab_size: 248320`; the padded rows are parameters, and `vocabulary` records the tokenizer's own count.
- `head-dimension` gives 256, the head dimension of the Gated Attention layers. The Gated DeltaNet layers have query-key and value heads of dimension 128, which the card gives separately; no property of the family records two head dimensions, so the linear-attention width is described here and in the body.
- `token-mixer` is left empty because the full-attention layers are [[Gated attention|Gated Attention]], an entry of the catalogue, while the linear-attention layers are [[Gated DeltaNet]]; a model property takes one name, so both mixers are described here and in `layer-pattern` and `built-from`. `built-from` names [[Gated DeltaNet]], the linear-attention mixer, and `layer-pattern` records how the two alternate. The Gated Attention layer is a multi-head attention layer with an output gate (`attn_output_gate: true`) and grouped key-value heads.
- The configuration has no mixture-of-experts keys and gives one feed-forward width, so every block has a single dense feed-forward block; `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty. The card's Qwen3.5 Highlights describe the family's sparse mixture-of-experts, but the 27B configuration and the card's Model Overview give this model one dense feed-forward block per layer.
- `normalization` is [[RMSNorm]], read from the configuration's `rms_norm_eps`; the card does not name the normalization layer. The card and the configuration give no normalization placement, no query-key normalization and no form of the residual connection, so `norm-placement`, `qk-norm` and `connection` are left empty.
- The card gives the training stage as a pre-training and a post-training stage. It gives no number of pre-training tokens, no optimizer, no learning-rate schedule, no batch size, no training precision and no description of the pre-training data, and it gives no post-training recipe for this model, though its highlights name early fusion training on multimodal tokens and reinforcement learning scaled across million-agent environments, so `training-tokens`, `optimizer`, `schedule`, `batch-size`, `precision`, `data` and `post-training` are left empty.
- `reasoning-mode` is `switchable` because the card says the model thinks by default and documents obtaining a direct response by setting `enable_thinking` to false in the API parameters.
- The card reports benchmark scores for the language and vision-language evaluations; they are not properties of the family and are not recorded here.
