---
type: definition
kind: object
family: trained-model
summary: "DeepSeek-AI's open-weight mixture-of-experts language model of April 2026, with 1.6T parameters (49B active), hybrid Compressed Sparse Attention and Heavily Compressed Attention, and a one-million-token context."
axis: architecture
source: "[[deepseek2026v4]]"
locator: "Abstract; Section 4.2.1"
# Release
developer: DeepSeek-AI
released: "2026-04"
open-weights: true
license: MIT
modalities: text
config: https://huggingface.co/deepseek-ai/DeepSeek-V4-Pro/raw/main/config.json
# Size
parameters: 1.6e12
active-parameters: 4.9e10
layers: 61
width: 7168
ffn-width: 3072
head-dimension: 512
attention-heads: 128
key-value-heads: 1
vocabulary: 129280
context-length: 1048576
tied-embeddings: false
# Attention
layer-pattern: "2 HCA, then CSA and HCA alternating (CSA first)"
positional-encoding: ["[[RoPE]]", "[[YaRN]]"]
qk-norm: true
# Feed-forward
activation: "[[SwiGLU]]"
experts: 384
active-experts: 6
shared-experts: 1
routing: "[[DeepSeekMoE]]"
dense-layers: 0
# Residual stream
normalization: "[[RMSNorm]]"
connection: "[[Manifold-constrained hyper-connections]]"
# Pretraining
training-tokens: 3.3e13
optimizer: "[[Muon]]"
schedule: "[[Warmup-stable-decay]]"
batch-size: 94.4M tokens (maximum)
precision: [fp4, fp8]
multi-token-prediction: true
data: Mathematical text, code, web pages and long documents, including scientific papers and technical reports, on top of the DeepSeek-V3 corpus; more than 32T tokens
# Post-training
post-training: "[[Group relative policy optimization]]"
reasoning-mode: switchable
review: draft
---

**DeepSeek-V4-Pro** is a mixture-of-experts language model with 1.6 trillion parameters, 49 billion of them active on each token, released with open weights by DeepSeek-AI and made for a one-million-token context. Its 61 blocks each hold a [[DeepSeekMoE]] feed-forward block with 384 routed experts, one shared expert and 6 routed experts active per token, with the first three blocks sending tokens to experts by a fixed hash ([[Hash routing]]) and the rest balanced by an auxiliary-loss-free bias ([[Auxiliary-loss-free load balancing]]); its token mixers are Compressed Sparse Attention and Heavily Compressed Attention in a hybrid pattern, with partial [[RoPE]] on the last 64 dimensions (the released configuration extends it by [[YaRN]]; the report does not name YaRN), [[RMSNorm]] on queries and keys, and [[Manifold-constrained hyper-connections]] in place of the usual residual connection. It was pretrained on 33T tokens with [[Muon]] for the majority of parameters and AdamW for the embedding, prediction head, RMSNorm weights and mHC static parameters, under a [[Warmup-stable-decay]] schedule, and post-trained by supervised fine-tuning, [[Group relative policy optimization]] and on-policy distillation from more than ten domain-specific teacher models.

```quote
We present a preview version of DeepSeek-V4 series, including two strong Mixture-of-Experts (MoE) language models — DeepSeek-V4-Pro with 1.6T parameters (49B activated) and DeepSeek-V4-Flash with 284B parameters (13B activated) — both supporting a context length of one million tokens. DeepSeek-V4 series incorporate several key upgrades in architecture and optimization: (1) a hybrid attention architecture that combines Compressed Sparse Attention (CSA) and Heavily Compressed Attention (HCA) to improve long-context efficiency; (2) Manifold-Constrained Hyper-Connections (mHC) that enhance conventional residual connections; (3) and the Muon optimizer for faster convergence and greater training stability.
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights, which agrees with Section 4.2.1 of the report on the depth, width, feed-forward width, head dimension and query heads, and with the abstract on the context length, and adds the exact vocabulary (129,280 tokens), the single key-value head and the untied input and output embeddings.
- The report uses Muon for the majority of parameters but AdamW for the embedding, the prediction head, the weights of all RMSNorm modules and the static biases and gating factors of mHC (Sections 2.4 and 4.2.2). The `optimizer` property names Muon, the optimizer of the majority.
- The report and the model card give 1.6T parameters and 49B activated parameters. The safetensors metadata of the released weights count 1,598,839,674,782 parameters in all, and the entry keeps the report's two-significant-figure value; the activated count is the report's and no exact count is published.
- The configuration gives a compression ratio of 4 or 128 for every attention layer, with the first two layers at 128 and the rest alternating 4 and 128, which is the hybrid HCA and CSA pattern of Section 2.3. The last ratio, 0, belongs to the multi-token-prediction module rather than to one of the 61 blocks.
- The configuration sets `"rope_scaling": {"type": "yarn", "factor": 16}` with an original context of 65,536 tokens. The report states the partial rotary embedding and the one-million-token context but does not name YaRN.
- The report does not state where normalization stands relative to each block, so `norm-placement` is left empty.
- The report gives the post-training pipeline as supervised fine-tuning, reinforcement learning with Group Relative Policy Optimization for each domain expert, and then on-policy distillation from more than ten teachers (Section 5.1). There is no entry for supervised fine-tuning or on-policy distillation in the families that `post-training` takes, so only GRPO is named there; the entry names no `distilled-from`, because the teachers are not released models.