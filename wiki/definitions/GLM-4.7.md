---
type: definition
kind: object
family: trained-model
summary: "Zhipu AI's 358-billion-parameter open-weight mixture-of-experts language model of December 2025, with 8 of 160 routed experts active per token and thinking modes that can be turned on or off per turn."
axis: architecture
source: "[[glm2025agentic]]"
locator: "Section 2.1, Table 1"
# Release
developer: "Zhipu AI"
released: "2025-12"
open-weights: yes
license: MIT
modalities: text
config: https://huggingface.co/zai-org/GLM-4.7/raw/main/config.json
# Size
parameters: 358337791296
active-parameters:
layers: 92
width: 5120
ffn-width: 1536
head-dimension: 128
attention-heads: 96
key-value-heads: 8
vocabulary: 151552
context-length: 202752
tied-embeddings: no
# Attention
token-mixer: "[[Grouped-query attention]]"
positional-encoding: "[[RoPE]]"
qk-norm: yes
# Feed-forward
activation: "[[SwiGLU]]"
experts: 160
active-experts: 8
shared-experts: 1
routing: "[[Auxiliary-loss-free load balancing]]"
dense-layers: 3
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement:
connection:
# Pretraining
training-tokens: 23000000000000
optimizer: "[[Muon]]"
schedule: "[[Cosine decay]]"
batch-size: "16M to 64M tokens (warm-up over the first 500B tokens, then constant)"
precision: bf16
multi-token-prediction: yes
data: "Webpages, social media, books, papers and code repositories: English and Chinese web with quality buckets, Fineweb-2 for multilingual text, GitHub code, and math and science text"
# Post-training
post-training: ["[[Expert iteration]]", "[[Group relative policy optimization]]"]
reasoning-mode: switchable
distilled-from:
review: draft
---

**GLM-4.7** is Zhipu AI's 358-billion-parameter open-weight mixture-of-experts language model of December 2025, whose 92 blocks hold grouped-query attention with 96 query heads and 8 key and value heads of width 128, partial rotary position embeddings and QK-Norm, under a [[RMSNorm]] normalization named by the configuration and by the report's Muon sentence, whose placement no source states. The first three blocks hold a dense feed-forward block of width 12288 with the [[SwiGLU]] activation; the other 89 hold [[Auxiliary-loss-free load balancing|routed]] experts, 160 of width 1536 with 8 active per token and one shared expert that every token uses, under a sigmoid gate. One further multi-token prediction layer supports speculative decoding at inference. The released configuration was read for the architecture numbers; the technical report that the model card names, [[glm2025agentic]], states the architecture of the GLM-4.5 series from which the model descends, and its Table 1 agrees with the configuration on every number the configuration carries that Table 1 lists, except the context length; Table 1 gives no vocabulary size, which only the configuration carries.

```quote
In the GLM-4.5 series, we adopt the MoE architecture, which improves the computational efficiency of both training and inference. We employ loss-free balance routing [...] and sigmoid gates for MoE layers [...]. [...] In the self-attention component, we employ Grouped-Query Attention with partial RoPE. [...] We also incorporate QK-Norm [...] to stabilize the range of attention logits. [...] we add an MoE layer as the MTP (Multi-Token Prediction) layer [...] to support speculative decoding during inference.
```

## Remarks

- The model card on Hugging Face names [[glm2025agentic]] as the technical report of GLM-4.7 and lists no report of its own; the report describes the GLM-4.5 series, and its Table 1 matches the released configuration on the number of layers, the widths, the heads and the experts. The facts of the report are therefore read as the facts of GLM-4.7, with this caveat. The numbers that only the card or the configuration give are: the release of December 2025, the MIT licence, the exact parameter count, the context length and the switchable thinking mode. The report's Section 2.1 and its Table 1 say nothing about decoder-only structure, about the residual connections or about where the normalization stands in each block; `norm-placement` and `connection` are therefore left out, and `normalization` names only the RMSNorm the configuration and the report's Muon sentence name.
- The `parameters` property is the total of the safetensors metadata of the released weights, 358,337,791,296 parameters, which the model card displays as "358B params"; the report gives 355B total for GLM-4.5, counting the MTP layer but not the word embeddings and the output layer, and no source gives the number of parameters that act on one token of GLM-4.7, so `active-parameters` is left out.
- The `ffn-width` property is the width of one expert, 1536; the three dense blocks hold a feed-forward block of width 12288.
- The `context-length` property is the 202,752 of the released configuration, `max_position_embeddings`; the report extends the sequence length to 131,072 during mid-training and the model card recommends 131,072 new tokens by default.
- The `activation` property is [[SwiGLU]]: the configuration names the activation `silu`, and the configuration of the GLM-4.5 weights that the report describes is the same; the report itself names no activation.
- The `post-training` property names [[Expert iteration]] and [[Group relative policy optimization]]: the report divides post-training into expert training in three domains and unified training by self-distillation of the experts, with supervised fine-tuning at the start of both stages, and its RL algorithm builds on GRPO excluding the KL loss term; the abstract names the whole of it expert model iteration and reinforcement learning.
- The `training-tokens` property is the 23T tokens of the report, the multi-stage pre-training of the GLM-4.5 series; no source gives the number for GLM-4.7 alone. The `optimizer` and `schedule` properties are from the report as well: the Muon optimizer for all parameters except word embeddings, biases and RMSNorm weights, and a cosine decay schedule with warm-up from 0 to 2.5e-4 and decay to 2.5e-5. The `batch-size` property is the batch-size warm-up of the report, from 16M to 64M tokens over the first 500B tokens. The `data` property is what the report's Section 2.2 discloses.
- The `precision` property is bfloat16, the format of the released weights; the report describes BF16 training and FP8 inference for the rollout phase of the RL training. The `multi-token-prediction` property is yes: the configuration of GLM-4.7 carries one multi-token prediction layer (`num_nextn_predict_layers: 1`); the report's Section 2.1 states the MTP layer for GLM-4.5 and GLM-4.5-Air, and its 0.3-to-0.1 loss weight belongs to its training of those models, not to any statement about GLM-4.7.
- The `reasoning-mode` property is switchable: the model card describes interleaved, preserved and turn-level thinking, with thinking that can be turned off for a turn.