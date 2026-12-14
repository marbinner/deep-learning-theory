---
type: definition
kind: object
family: trained-model
summary: "The Qwen Team's open-weight mixture-of-experts language model of April 2026, with 35 billion parameters in all and 3 billion active, and ten groups of three Gated DeltaNet layers and one Gated Attention layer."
axis: architecture
source: "[[qwenmodelcard]]"
locator: "Model Overview"
# Release
developer: "Alibaba's Qwen team"
released: "2026-04"
open-weights: true
license: Apache 2.0
modalities: [text, image, video]
config: https://huggingface.co/Qwen/Qwen3.6-35B-A3B/raw/main/config.json
# Size
parameters: 3.5e10
active-parameters: 3.0e9
layers: 40
width: 2048
ffn-width: 512
head-dimension: 256
attention-heads: 16
key-value-heads: 2
vocabulary: 248320
context-length: 262144
tied-embeddings: false
# Attention
token-mixer: "[[Gated DeltaNet]]"
layer-pattern: "10 × (3 Gated DeltaNet : 1 Gated Attention)"
positional-encoding: "[[RoPE]]"
qk-norm: true
# Feed-forward
activation: "[[SwiGLU]]"
experts: 256
active-experts: 8
shared-experts: 1
routing:
dense-layers: 0
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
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
review: draft
---

**Qwen3.6-35B-A3B** is the Qwen Team's open-weight causal language model with a vision encoder, the first open-weight variant of Qwen3.6, released in April 2026 with 35 billion parameters in all and 3 billion that act on one token. Its 40 blocks are ten repetitions of three [[Gated DeltaNet]] layers and one Gated Attention layer, and every one of them is followed by a mixture of experts with 256 routed experts of width 512, of which 8 act on a token, and one further expert that is shared by every token. The Gated DeltaNet layers have 32 value heads and 16 query and key heads of dimension 128; the Gated Attention layers have 16 query heads and 2 key and value heads of dimension 256, and their rotary position embedding has dimension 64. The vocabulary is 248,320 tokens, the context is 262,144 tokens natively and is extensible to 1,010,000 with YaRN scaling, and the model is trained with multi-token prediction. The card presents the release as an upgrade for agentic coding, with an option that keeps the reasoning traces of earlier messages.

```quote
- Type: Causal Language Model with Vision Encoder
- Training Stage: Pre-training & Post-training
- Language Model
    - Number of Parameters: 35B in total and 3B activated
    - Hidden Dimension: 2048
    - Token Embedding: 248320 (Padded)
    - Number of Layers: 40
    - Hidden Layout: 10 × (3 × (Gated DeltaNet → MoE) → 1 × (Gated Attention → MoE))
    - Gated DeltaNet:
        - Number of Linear Attention Heads: 32 for V and 16 for QK
        - Head Dimension: 128
    - Gated Attention:
        - Number of Attention Heads: 16 for Q and 2 for KV
        - Head Dimension: 256
        - Rotary Position Embedding Dimension: 64
    - Mixture Of Experts
        - Number of Experts: 256
        - Number of Activated Experts: 8 Routed + 1 Shared
        - Expert Intermediate Dimension: 512
    - LM Output: 248320 (Padded)
    - MTP: trained with multi-steps
- Context Length: 262,144 natively and extensible up to 1,010,000 tokens.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, which gives 40 text layers, a hidden size of 2048, 16 query heads and 2 key and value heads of dimension 256, a vocabulary of 248,320 tokens, a maximum of 262,144 positions, 256 routed experts of width 512 with 8 active and one shared, and input and output embeddings that do not share their weights. It agrees with the card's Model Overview on the depth, the width, the heads, the two head dimensions, the experts and the context.
- `layers` counts the 40 text blocks of the configuration's `num_hidden_layers`. The vision encoder has 27 blocks of its own (`vision_config.depth`), and the configuration adds `mtp_num_hidden_layers` of 1 for the multi-token-prediction module, which is not among the 40.
- `head-dimension` and `attention-heads` are those of the Gated Attention layers, 256 and 16. The Gated DeltaNet layers have 16 query and key heads and 32 value heads of dimension 128, the configuration's `linear_num_key_heads`, `linear_num_value_heads`, `linear_key_head_dim` and `linear_value_head_dim`.
- `ffn-width` is the width of one expert, the configuration's `moe_intermediate_size` of 512; the shared expert has the same width (`shared_expert_intermediate_size`).
- The card does not name the activation. The language model's configuration sets `hidden_act` to `silu`, and the routed experts have a fused `gate_up_proj` beside their `down_proj` in the released weights, while the shared expert has separate `gate_proj` and `up_proj` beside its `down_proj`; the block is the gated linear unit with the SiLU gate of [[SwiGLU]]. Every one of the 40 layers has those experts and no dense feed-forward block, so `dense-layers` is 0.
- The card calls the full-attention layers Gated Attention and gives 16 query heads and 2 key and value heads, so each key and value head is shared by eight query heads. The wiki has no entry for that gated attention, so `token-mixer` names only the Gated DeltaNet layers, which 30 of the 40 layers carry, and `layer-pattern` gives the alternation. The configuration sets `attn_output_gate`, and the released weights have a query and a key normalization (`q_norm`, `k_norm`) in each of those layers, which the card does not mention; `qk-norm` is true from the released weights.
- The card gives no routing rule. The configuration sets `router_aux_loss_coef` to 0.001, so the load of the experts is balanced with an auxiliary loss, but no written entry of the `routing` family states that rule, and the planned [[Sparsely-gated mixture of experts]] adds a noisy router that the configuration does not show, so `routing` is left empty.
- The card does not say where the normalization stands. The released weights have an `input_layernorm` and a `post_attention_layernorm` in every block, which is one normalization before each sub-block, so `norm-placement` is `pre`.
- `positional-encoding` is [[RoPE]]. The configuration sets a multimodal rotary embedding (`mrope_interleaved` with sections 11, 11 and 10) and a `partial_rotary_factor` of 0.25, so 64 of the 256 dimensions of each query and key are rotated, which the card gives as the rotary position embedding dimension.
- The card counts 35 B parameters for the language model, 3 B of them active, and gives no count for the vision encoder. The index of the released safetensors files records 71,903,645,408 bytes in all, and the model page shows that as 36 B. The entry gives the card's 35 B and 3 B.
- The card gives April 2026 in its citation block and the Apache 2.0 licence in its repository header. It gives no training tokens, optimizer, schedule, batch size, training precision or training data, no post-training method and no model whose outputs it was trained on, so those properties are left empty. The configuration's `dtype` of `bfloat16` is the format of the released weights, not a statement about the precision of training.
- The card describes thinking mode as the default and a direct answer through the `enable_thinking` parameter, so `reasoning-mode` is `switchable`; it also says that the model does not officially support the `/think` and `/nothink` soft switch of Qwen3.
- The card's pipeline tag is image-text-to-text, and it documents image and video inputs, so `modalities` gives text, image and video. It does not describe the residual connections, so `connection` is left empty.
