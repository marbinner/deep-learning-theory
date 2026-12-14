---
type: definition
kind: object
family: trained-model
summary: "The Qwen Team's open-weight dense vision-language model of August 2026, with 27 billion parameters, a 3:1 hybrid of Gated DeltaNet and gated attention, and a 262,144-token context."
axis: architecture
source: "[[qwen38modelcard]]"
locator: "Lead paragraph; Model Overview"
# Release
developer: "Alibaba's Qwen team"
released: "2026-08"
open-weights: true
license: Apache-2.0
modalities: [text, image, video]
config: https://huggingface.co/Qwen/Qwen3.8-27B/raw/main/config.json
# Size
parameters: 27781427952
active-parameters:
layers: 64
width: 5120
ffn-width: 17408
head-dimension: 256
attention-heads: 24
key-value-heads: 4
vocabulary: 248320
context-length: 262144
tied-embeddings: false
# Attention
token-mixer: ["[[Gated DeltaNet]]", "[[Grouped-query attention]]"]
layer-pattern: "3 Gated DeltaNet : 1 Gated Attention, repeated 16 times"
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
review: draft
---

**Qwen3.8-27B** is the Qwen Team's open-weight causal language model with a vision encoder: a dense model of 27 billion parameters, released under the Apache-2.0 licence, that takes text, images and video and answers in a thinking mode that can be switched off per request. Its 64 blocks repeat 16 times a group of three blocks whose token mixer is a [[Gated DeltaNet]] and one whose token mixer is the card's [[Gated attention|Gated Attention]], grouped-query attention over 24 query heads and 4 key and value heads of dimension 256 with a swish output gate, with 64 of those dimensions rotated by [[RoPE]]; the linear-attention layers have 16 query and key heads and 48 value heads of dimension 128. Its feed-forward blocks are dense and 17,408 wide, with the [[SiLU]] activation, and its normalization is [[RMSNorm]]. The vocabulary is 248,320 tokens, the context is 262,144 tokens natively and extensible to 1,000,000, and one further block is trained for multi-token prediction. The card states no pretraining data, token count, optimizer, schedule, batch size or precision, and no post-training method.

```quote
Following the widespread community adoption of the Qwen3.5 and Qwen3.6 series, we are pleased to introduce Qwen3.8, the most capable generation in the Qwen open-model family to date. Built on the architectural foundation of Qwen3.5, Qwen3.8 delivers substantial gains across coding, professional work, research, and long-horizon agentic tasks. Qwen3.8-27B brings these advances to a compact, deployment-friendly dense model: a native vision-language model that understands images and videos, with flexible thinking control, designed to carry complex, multi-step tasks through to completion with greater reliability.
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights, whose address is in `config`. They agree with the Model Overview of the model card on the 64 layers, the hidden dimension of 5120, the feed-forward width of 17,408, the 24 query and 4 key and value heads of dimension 256, the 16 query and key heads and 48 value heads of dimension 128, the vocabulary of 248,320 tokens, the context of 262,144 tokens and multi-token prediction.
- The card gives 27B parameters for the language model. The safetensors metadata of the eighteen weight files counts 27,781,427,952 parameters in all, which include the vision encoder and the multi-token-prediction block, and `parameters` is that exact count.
- `head-dimension` is the dimension of the full-attention heads. The linear-attention heads of the Gated DeltaNet have dimension 128, the configuration's `linear_key_head_dim` and `linear_value_head_dim`.
- The full-attention layers are the card's "Gated Attention", the catalogue's [[Gated attention]]: the configuration sets `attn_output_gate` true with `output_gate_type` "swish", and neither the card nor the configuration says where the gate applies or what it multiplies. `token-mixer` names [[Grouped-query attention]], the attention those layers use.
- The configuration's `layer_types` lists 64 layers in 16 repetitions of three `linear_attention` layers and one `full_attention` layer, with `full_attention_interval` 4, which is the card's hidden layout of 16 groups of three Gated DeltaNet blocks and one Gated Attention block.
- `positional-encoding` is [[RoPE]]: `partial_rotary_factor` 0.25 rotates 64 of the 256 dimensions of each full-attention head, with `rope_theta` 10,000,000, and the configuration sets `mrope_interleaved` true with `mrope_section` [11, 11, 10]. The wiki has no entry for that multimodal form.
- The card does not name the activation of the feed-forward blocks, and the configuration's `hidden_act` is `silu`, which is [[SiLU]]. Neither source says whether the feed-forward block is gated.
- The card does not say where the normalization stands, what the residual connections are, or whether queries and keys are normalized, so `norm-placement`, `connection` and `qk-norm` are left empty. The configuration gives `rms_norm_eps` 1e-6, which is why `normalization` is [[RMSNorm]].
- The card states no pretraining data, token count, optimizer, schedule, batch size or precision, and no post-training method, so those properties are left empty. It calls the released checkpoint the post-trained model and says that multi-token prediction is trained with multiple steps; the configuration gives one multi-token-prediction layer (`mtp_num_hidden_layers` 1).
- `released` is August 2026: the citation block of the card gives the Qwen3.8 announcement as of August 2026, and the repository of the released weights was created on 2026-08-05.
