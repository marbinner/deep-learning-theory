---
type: definition
kind: object
family: trained-model
summary: "Alibaba's Qwen team's open-weight multimodal mixture-of-experts model of February 2026, with 397 billion parameters, 17 billion active on a token, and 60 layers alternating Gated DeltaNet and gated attention."
axis: architecture
source: "[[Qwen3.5-397B-A17B model card]]"
locator: "Model Overview"
# Release
developer: "Alibaba's Qwen team"
released: "2026-02"
open-weights: true
license: "Apache 2.0"
modalities: [text, image, video]
config: https://huggingface.co/Qwen/Qwen3.5-397B-A17B/raw/main/config.json
# Size
parameters: 403397928944
active-parameters: 1.7e10
layers: 60
width: 4096
ffn-width: 1024
head-dimension: 256
attention-heads: 32
key-value-heads: 2
vocabulary: 248320
context-length: 262144
tied-embeddings: false
# Attention
token-mixer: "[[Gated DeltaNet]]"
layer-pattern: "15 groups of 3 Gated DeltaNet : 1 Gated Attention"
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
reasoning-mode: switchable
distilled-from:
review: draft
---

**Qwen3.5-397B-A17B** is Alibaba Qwen team's open-weight multimodal mixture-of-experts language model of February 2026, a causal decoder with a vision encoder that takes text, images and video and generates text. Its 60 blocks follow a repeating pattern of three [[Gated DeltaNet]] blocks and one gated-attention block, each block carrying a mixture of 512 experts of width 1024 of which 10 routed experts and one shared expert act on a token. The Gated DeltaNet blocks are linear attention with a fixed-size matrix state; the gated-attention blocks have 32 query heads and 2 key and value heads of dimension 256, and positions enter through [[RoPE]] on 64 dimensions. The language model has 397 billion parameters in total and 17 billion active on a token, and the released tensors total 403,397,928,944 with the vision encoder and the multi-token-prediction module. It is trained with multi-step multi-token prediction, has a native context of 262,144 tokens that extends to 1,010,000, and operates in thinking mode by default, which the API can turn off. The blocks normalize with [[RMSNorm]] and the experts use the [[SiLU]] activation, as the released configuration has them.

```quote
Type: Causal Language Model with Vision Encoder
Training Stage: Pre-training & Post-training
Language Model
Number of Parameters: 397B in total and 17B activated
Hidden Dimension: 4096
Token Embedding: 248320 (Padded)
Number of Layers: 60
Hidden Layout: 15 * (3 * (Gated DeltaNet -> MoE) -> 1 * (Gated Attention -> MoE))
Gated DeltaNet:
Number of Linear Attention Heads: 64 for V and 16 for QK
Head Dimension: 128
Gated Attention:
Number of Attention Heads: 32 for Q and 2 for KV
Head Dimension: 256
Rotary Position Embedding Dimension: 64
Mixture Of Experts
Number of Experts: 512
Number of Activated Experts: 10 Routed + 1 Shared
Expert Intermediate Dimension: 1024
LM Output: 248320 (Padded)
MTP: trained with multi-steps
Context Length: 262,144 natively and extensible up to 1,010,000 tokens.
```

## Remarks

- The numbers of the architecture are those of the Model Overview of the model card and of the released `config.json`, which agree on 60 layers (`num_hidden_layers`), a hidden size of 4096 (`hidden_size`), 32 query heads (`num_attention_heads`) and 2 key and value heads (`num_key_value_heads`) of dimension 256 (`head_dim`), 512 experts (`num_experts`) of width 1024 (`moe_intermediate_size` and `shared_expert_intermediate_size`) with 10 active (`num_experts_per_tok`) and one shared, a vocabulary of 248320 (`vocab_size`), 262,144 positions (`max_position_embeddings`) and the 3-to-1 pattern (`full_attention_interval` 4, and `layer_types` in groups of three `linear_attention` and one `full_attention`). The configuration also sets `tie_word_embeddings` to false and `hidden_act` to `silu`, and has an RMS-norm epsilon (`rms_norm_eps`).
- `parameters` is the total of the released safetensors, 403,397,928,944 (403,397,920,304 in BF16 and 8,640 in F32), which counts the vision encoder and the multi-token-prediction module as well as the language model. The card gives 397B for the language model and 17B activated, the two numbers of the model's name, and `active-parameters` is its 17B.
- `head-dimension` is 256, the head dimension of the gated-attention blocks. The Gated DeltaNet heads have dimension 128, as the card says and as `linear_key_head_dim` and `linear_value_head_dim` give; the property records the attention head, and the linear-attention head is in the remark.
- `activation` is [[SiLU]] because the configuration sets `hidden_act` to `silu`; the card does not name the activation.
- `normalization` is [[RMSNorm]] because the configuration sets `rms_norm_eps`; the card does not name the normalization. Neither source says where it stands relative to each block, whether queries and keys are normalized before their product, or the form of the residual connection, so `norm-placement`, `qk-norm` and `connection` are left empty.
- `token-mixer` names [[Gated DeltaNet]], one of the two token mixers of the model. The gated-attention blocks are the other, and no entry of the `token-mixer` family describes them, so the property names one of the two and `layer-pattern` gives the alternation.
- `routing` is left empty. The configuration sets `router_aux_loss_coef` to 0.001, but neither the card nor the configuration states the routing rule, and no entry of the `routing` family describes this mixture; [[Auxiliary-loss-free load balancing]] is a different rule, [[DeepSeekMoE]] a different architecture, and the planned [[Sparsely-gated mixture of experts]] has a noisy router and a balancing loss that the card does not state.
- `multi-token-prediction` is true: the card says the model is trained with multi-step MTP, and the configuration has one MTP layer (`mtp_num_hidden_layers` 1).
- `reasoning-mode` is switchable: the card says the model thinks by default and that a direct response can be obtained by setting the API parameters, while the `/think` and `/nothink` soft switch of Qwen3 is not officially supported.
- `released` is 2026-02 from the citation block of the card, which dates the model and its blog post to February 2026; the Hugging Face repository was created on 2026-02-16.
- `modalities` includes video because the card gives video inputs and video-understanding benchmarks beside text and images.
- The card gives no pretraining token count, data mixture, optimizer, learning-rate schedule, batch size or training precision, so `training-tokens`, `data`, `optimizer`, `schedule`, `batch-size` and `precision` are left empty. Of post-training it says that reinforcement learning was scaled across million-agent environments with progressively complex task distributions, but it names no algorithm or loss, so `post-training` is left empty. It names no model from which this one was distilled, so `distilled-from` is empty too.
- `dense-layers` is 0 because `mlp_only_layers` is empty and every block of the card's layout carries a mixture of experts.
