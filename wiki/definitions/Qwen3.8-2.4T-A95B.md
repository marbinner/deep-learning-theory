---
type: definition
kind: object
family: trained-model
summary: "Alibaba's Qwen team's open-weight text-only mixture-of-experts model of August 2026, with 2.4 trillion parameters, 95 billion active on a token, 92 layers and a 262,144-token context."
axis: architecture
source: "[[Qwen3.8-2.4T-A95B model card]]"
locator: "Model Overview"
# Release
developer: "Alibaba's Qwen team"
released: "2026-08"
open-weights: true
license: "Qwen3.8-Max License"
modalities: [text]
config: https://huggingface.co/Qwen/Qwen3.8-2.4T-A95B/raw/main/config.json
# Size
parameters: 2446182725504
active-parameters: 9.5e10
layers: 92
width: 8192
ffn-width: 2048
head-dimension: 256
attention-heads: 64
key-value-heads: 4
vocabulary: 248320
context-length: 262144
tied-embeddings: false
# Attention
token-mixer: ["[[Gated DeltaNet]]", "[[Grouped-query attention]]"]
layer-pattern: "23 × (3 Gated DeltaNet : 1 Gated Attention)"
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[SiLU]]"
experts: 512
active-experts: 10
shared-experts: 1
routing:
dense-layers: 0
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
reasoning-mode: always
distilled-from:
review: draft
---

**Qwen3.8-2.4T-A95B** is the Qwen Team's open-weight text-only causal language model of August 2026, a sparse mixture-of-experts decoder with 2.4 trillion parameters of which 95 billion act on a token. The card presents it as the first Qwen-Max-class model in open release and as the base of the hosted Qwen3.8-Max, which adds vision input, non-thinking support, a 1M context and built-in tools. Its 92 blocks repeat 23 times a group of three blocks whose token mixer is a [[Gated DeltaNet]], linear attention with 16 query and key heads and 128 value heads of dimension 128, and one block whose token mixer is the card's [[Gated attention|Gated Attention]], [[Grouped-query attention|grouped-query attention]] over 64 query heads and 4 key and value heads of dimension 256, with 64 of those dimensions rotated by [[RoPE]]. Every block carries a mixture of 512 experts of intermediate dimension 2048, of which 10 routed experts and one shared expert act on a token. The residual stream is 8192 wide and the released configuration's normalization is [[RMSNorm]], the experts' activation is [[SiLU]], the vocabulary is 248,320 tokens, the native context is 262,144 tokens and extends to 1,010,000, and one further block is trained for multi-token prediction. The released weights total 2,446,182,725,504 parameters. The model is text-only and requires thinking for every interaction, and the card states no pretraining data, token count, optimizer, schedule, batch size or precision, and no post-training method.

```quote
Type: Causal Language Model
Training Stage: Pre-training & Post-training
Language Model
Number of Parameters: 2.4T in total and 95B activated
Hidden Dimension: 8192
Token Embedding: 248,320 (Padded)
Number of Layers: 92
Hidden Layout: 23 × (3 × (Gated DeltaNet → MoE) → 1 × (Gated Attention → MoE))
Gated DeltaNet:
Number of Linear Attention Heads: 128 for V and 16 for QK
Head Dimension: 128
Gated Attention:
Number of Attention Heads: 64 for Q and 4 for KV
Head Dimension: 256
Rotary Position Embedding Dimension: 64
Mixture of Experts:
Number of Experts: 512
Number of Activated Experts: 10 Routed + 1 Shared
Expert Intermediate Dimension: 2048
LM Output: 248,320 (Padded)
MTP (Multi-Token Prediction): trained with multiple steps
Context Length: 262,144 natively and extensible up to 1,010,000 tokens.
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights, whose address is in `config`, and they agree with the Model Overview of the model card on the 92 layers, the hidden dimension of 8192, the 64 query and 4 key and value heads of dimension 256, the 16 query and key heads and 128 value heads of dimension 128, the 512 experts of intermediate dimension 2048, the vocabulary of 248,320 tokens, the native context of 262,144 tokens and multi-token prediction.
- The card gives 2.4 trillion parameters in total and 95 billion activated. The safetensors metadata of the 213 weight files counts 2,446,182,725,504 parameters in bfloat16, and `parameters` is that exact count; `active-parameters` is the card's 95 billion.
- `head-dimension` is the dimension of the full-attention heads. The linear-attention heads of the Gated DeltaNet have dimension 128, the configuration's `linear_key_head_dim` and `linear_value_head_dim`.
- `token-mixer` names the card's two blocks: [[Gated DeltaNet]] and [[Grouped-query attention]]. The full-attention blocks are the card's "Gated Attention", which the catalogue defines as [[Gated attention]]; the configuration sets `attn_output_gate` true with `output_gate_type` "swish", and neither the card nor the configuration says where the gate applies or what it multiplies, while the catalogue's definition of the layer is the sigmoid gate of its own source. The attention those blocks compute is grouped-query attention, 64 query heads and 4 key and value heads, which is what `token-mixer` names, as in the sibling entry [[Qwen3.8-27B]].
- The configuration's `layer_types` lists 92 layers in 23 repetitions of three `linear_attention` layers and one `full_attention` layer, with `full_attention_interval` 4, which is the card's hidden layout of 23 groups of three Gated DeltaNet blocks and one Gated Attention block.
- `dense-layers` is 0 because the card's hidden layout puts a mixture of experts after every block. The configuration sets `num_experts_per_tok` 10, `num_experts` 512 and `router_aux_loss_coef` 0.001, an auxiliary-loss load-balancing coefficient, but neither source states the router's scoring function, so `routing` is left empty.
- `positional-encoding` is [[RoPE]]: `partial_rotary_factor` 0.25 rotates 64 of the 256 dimensions of each full-attention head, with `rope_theta` 10,000,000.
- The card does not name the activation of the feed-forward blocks or the normalization layer, and the configuration's `hidden_act` is `silu`, which is [[SiLU]], and its `rms_norm_eps` is 1e-6, which is [[RMSNorm]]. The card does not say where the normalization stands, what the residual connections are, or whether queries and keys are normalized, so `norm-placement`, `connection` and `qk-norm` are left empty.
- The card states no pretraining data, token count, optimizer, schedule, batch size or precision, and no post-training method, so those properties are left empty. It calls the released checkpoint the post-trained model and says that multi-token prediction is trained with multiple steps; the configuration gives one multi-token-prediction layer (`mtp_num_hidden_layers` 1).
- `license` is the licence text's own name: the Hub records the licence as a custom one named `qwen3.8-max`, and the file `LICENSE` is headed "Qwen3.8-Max License". It is not an open-source licence.
- `released` is August 2026: the citation block of the card dates the Qwen3.8 announcement to August 2026, and the repository of the released weights was created on 2026-08-08.
