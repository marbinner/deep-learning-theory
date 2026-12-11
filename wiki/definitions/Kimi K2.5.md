---
type: definition
kind: object
family: trained-model
summary: "Moonshot AI's open-weight native multimodal agentic model of 2026: a 1.04-trillion-parameter mixture-of-experts language model, 32 billion active per token, jointly pretrained on 15 trillion text and vision tokens atop Kimi K2."
axis: architecture
source: "[[kimiteam2026kimik25]]"
locator: "Section 4"
# Release
developer: Moonshot AI
released: "2026-01"
open-weights: true
license: Modified MIT
modalities: [text, image, video]
config: https://huggingface.co/moonshotai/Kimi-K2.5/raw/main/config.json
# Size
parameters: 1.04e12
active-parameters: 3.2e10
layers: 61
width: 7168
ffn-width: 2048
head-dimension: 128
attention-heads: 64
key-value-heads: 64
vocabulary: 163840
context-length: 262144
tied-embeddings: false
# Attention
token-mixer: "[[Multi-head latent attention]]"
positional-encoding: "[[YaRN]]"
# Feed-forward
activation: "[[SwiGLU]]"
experts: 384
active-experts: 8
shared-experts: 1
dense-layers: 1
# Residual stream
normalization: "[[RMSNorm]]"
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 1.5e13
# Post-training
reasoning-mode: switchable
review: draft
---

**Kimi K2.5** is Moonshot AI's open-weight native multimodal agentic model: the Kimi K2 mixture-of-experts language model — 1.04 trillion parameters of which 32 billion act on each token, every layer routing each token to 8 of its 384 experts plus the one shared expert, with a dense feed-forward block in the first layer only — jointly pretrained on approximately 15 trillion mixed visual and text tokens atop the Kimi K2 checkpoint, with a MoonViT-3D vision encoder and an MLP projector, and post-trained by supervised fine-tuning on synthesized responses and by joint text-vision reinforcement learning that introduces Agent Swarm, a parallel orchestration of frozen subagents. Its 61 blocks of width 7168 each attend with [[Multi-head latent attention]], its 64 query heads carrying a per-head dimension of 128 and a rotary part of 64, under the [[RMSNorm]] of the residual stream and [[Residual connection]], the feed-forward blocks using [[SwiGLU]], positions encoded by the [[YaRN]] extension of the rotary embeddings, and it answers in a thinking mode or an instant mode. The report states the design in three parts and gives the size of the language model:

```quote
The foundation of Kimi K2.5 is Kimi K2 [...], a trillion-parameter mixture-of-experts (MoE) transformer [...] model pre-trained on 15 trillion high-quality text tokens. [...] The model comprises 1.04 trillion total parameters with 32 billion activated parameters, utilizing 384 experts with 8 activated per token (sparsity of 48). [...] The multimodal architecture of Kimi K2.5 consists of three components: a three-dimensional native-resolution vision encoder (MoonViT-3D), an MLP projector, and the Kimi K2 MoE language model, following the design principles established in Kimi-VL [...].
```

## Remarks

- **Where the numbers come from.** The technical report states what the model is and its total and active parameter counts (1.04 trillion, 32 billion), its 384 experts with 8 activated per token and its MuonClip optimizer, and refers to the Kimi K2 technical report for the architecture design (Section 4.1). The numbers of the architecture are read from the configuration file of the released weights, which describes them and not a re-run of the training: 61 layers (`num_hidden_layers`), width 7168 (`hidden_size`), 64 attention heads (`num_attention_heads`), 64 key-value heads (`num_key_value_heads`), a vocabulary of 163840 (`vocab_size`), a context of 262144 (`max_position_embeddings`), untied embeddings (`tie_word_embeddings: false`), 384 routed experts (`n_routed_experts`) with 8 active (`num_experts_per_tok`) and 1 shared (`n_shared_experts`), one dense layer first (`first_k_dense_replace: 1`), the SiLU gate (`hidden_act: silu`), and the latent dimensions of multi-head latent attention, `kv_lora_rank: 512`, `q_lora_rank: 1536` and the per-head dimensions `qk_nope_head_dim: 128`, `qk_rope_head_dim: 64` and `v_head_dim: 128`. The model card lists the same numbers, with 1T total and 32B activated parameters and 384 experts of which 8 are selected per token.
- **Head dimension.** The report states no head dimension. The configuration gives the per-head dimensions of the latent attention: the query and key head has $128 + 64 = 192$ entries, of which the first 128 attend without position and the last 64 carry the rotary part, and the value head has 128. The entry gives 128, the width of the non-rotary part of the query and key head and of the value head.
- **Feed-forward width.** The experts have a hidden width of 2048 (`moe_intermediate_size`), which the entry gives as the feed-forward width. The dense first layer's hidden width is 18432 (`intermediate_size`).
- **What the report and the model card leave out.** The report does not state the number of layers, the width or the vocabulary; the configuration gives them. The report does state the context length: its Table 3 extends the sequence length to 262144 in the long-context stage and its evaluation settings use 256k tokens, which the configuration's `max_position_embeddings: 262144` also gives. The optimizer, the precision and the batch size of the joint pre-training are not stated for it: the report gives the MuonClip optimizer for Kimi K2 (Section 4.1) and for its own reinforcement learning (Section 4.4.2), and the configuration gives the bfloat16 format of the released weights, which is not a statement about training. The report names no routing entry for the mixture of experts, and the configuration gives only its knobs: a sigmoid scoring function, top-8 selection without an auxiliary loss, and one shared expert.
- **Post-training.** The report describes supervised fine-tuning on candidate responses synthesized from K2, K2 Thinking and in-house expert models (Section 4.4.1) and reinforcement learning that optimizes a clipped policy objective (Equation 1) whose baseline is the mean reward of the group of sampled responses, together with zero-vision SFT, joint text-vision RL and Agent Swarm (Sections 2.2, 2.3 and 3). The report gives the objective no algorithm name: it says the loss departs from the policy optimization algorithm used in K1.5 by introducing a token-level clipping mechanism (Section 4.4.2), and its own text names no reinforcement learning algorithm. The entry names no entry for it; the catalogue holds an entry for group relative policy optimization, whose baseline is likewise the mean reward of a group of samples without a critic, but the report does not name that algorithm for this model, so the entry does not link it. The fine-tuning data is synthesized from K2, K2 Thinking and in-house expert models (Section 4.4.1); the report does not say whether this counts as distillation.
- **Reasoning modes.** The model answers in a thinking mode and an instant mode, the latter switched on by a flag at inference (the model card), and the report describes the model as integrating "thinking and instant modes" (Section 1). The entry gives `reasoning-mode: switchable` for that.
- **What is not linked.** The entry names no entry for the vision encoder (MoonViT-3D) or for the routing of the experts: the catalogue holds neither an entry for the vision encoder nor one for the sigmoid top-8 routing of Kimi K2, and the hubs plan neither. The optimizer MuonClip is named in the body: the report states it for Kimi K2 and for the reinforcement learning of K2.5 (Sections 4.1 and 4.4.2), the catalogue plans an entry for Muon but not one for MuonClip, and the hub is not changed to plan one.
- **Release.** The weights went on Hugging Face on 2026-01-01 (the repository's creation date, from its API), the technical report is dated 2026-02-02, and both the code and the weights are released under the Modified MIT license (the model card).
- **Comparison.** The model card's summary table and the configuration agree on the layer count (61), the expert counts (384, 8 active, 1 shared), the attention-head count (64), the attention hidden dimension (7168) and the expert width (2048); the card gives the vocabulary as 160K where the configuration gives 163840, which is 160Ki.
