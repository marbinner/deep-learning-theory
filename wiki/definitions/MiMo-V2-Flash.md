---
type: definition
kind: object
family: trained-model
summary: "Xiaomi's open-weight 309B-parameter mixture-of-experts language model, with 15B active parameters, hybrid sliding-window and global attention, multi-token prediction and multi-teacher on-policy distillation."
axis: architecture
source: "[[mimo2026flash]]"
locator: "Section 2.1, Table 1"
# Release
developer: Xiaomi
released: "2025-12"
open-weights: true
license: MIT
modalities: text
config: https://huggingface.co/XiaomiMiMo/MiMo-V2-Flash/raw/main/config.json
# Size
parameters: 3.09e11
active-parameters: 1.5e10
layers: 48
width: 4096
ffn-width: 2048
head-dimension: 192
attention-heads: 64
key-value-heads:
vocabulary: 152576
context-length: 262144
tied-embeddings: false
# Attention
token-mixer: ["[[Sliding-window attention]]", "[[Grouped-query attention]]"]
layer-pattern: "5 sliding-window : 1 global; 39 sliding-window and 9 global layers, the first and the last global"
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
experts: 256
active-experts: 8
shared-experts: 0
routing: "[[Auxiliary-loss-free load balancing]]"
dense-layers: 1
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 2.7e13
optimizer: "[[AdamW]]"
schedule: "[[Warmup-stable-decay]]"
batch-size: "2,048"
precision: [fp8, bf16, fp32]
multi-token-prediction: true
data: "27 trillion tokens of public web content, books, academic papers, code, mathematics and STEM material, with long-form web documents and repository-level code emphasised, and about 5% synthetic reasoning data added in mid-training"
# Post-training
post-training:
reasoning-mode: switchable
distilled-from:
review: draft
---

**MiMo-V2-Flash** is an open-weight decoder-only mixture-of-experts language model of Xiaomi with 309 billion parameters, of which 15 billion act on one token. Its 48 blocks carry nine layers of global [[Grouped-query attention]] and 39 layers of [[Sliding-window attention]] with a window of 128 tokens, the global layers with 64 query heads and 4 key and value heads and the sliding-window layers with 64 and 8, head dimensions 192 for queries and keys and 128 for values, and [[RoPE]] applied to the first 64 dimensions of queries and keys. Every block but the first has a sparse mixture of 256 routed experts, 8 of them active per token, each of intermediate width 2048 and with no shared expert; the first block has a dense feed-forward network of width 16384. The experts are balanced by a per-expert bias that moves during training and by a sequence-wise auxiliary loss, and each attention head adds a learnable attention sink bias to the denominator of its softmax, as the report says; the released configuration enables the bias only for the sliding-window layers, which the report does not state. The report's measurements on a 32B dense model pretrained on 250B tokens show the 128-token hybrid with the bias recovering the degradation of the same window without it and surpassing the all-GA baseline. The blocks are pre-normalized with [[RMSNorm]] and joined by [[Residual connection|residual connections]], the feed-forward blocks use the [[SwiGLU]] activation, and the input and output embeddings are untied. It is pretrained on 27 trillion tokens with [[AdamW]] and the [[Warmup-stable-decay]] schedule in FP8 mixed precision, with a multi-token-prediction head that is replicated into three for speculative decoding, and post-trained by supervised fine-tuning, domain-specific reinforcement learning and Multi-Teacher On-Policy Distillation, an on-policy reverse-KL distillation from domain-specialized teachers.

```quote
MiMo-V2-Flash is mainly composed of repeated hybrid blocks that interleave Local Sliding Window Attention (SWA) and Global Attention (GA). It stacks $M=8$ hybrid blocks, each structured with $N=5$ consecutive SWA blocks followed by an GA block. The only exception is the very first Transformer block, which uses global attention with a dense Feed-Forward Network (FFN) to stabilize early representation learning. The sliding window size $W$ used in MiMo-V2-Flash is $128$. Both the SWA block and the GA block utilize the sparse MoE FFN. Each MoE layer comprises 256 experts in total, with 8 activated per token, and contains no shared experts.
```

## Remarks

- The configuration file of the released weights gives 48 layers, a hidden size of 4096, an intermediate size of 16384 for the dense block and 2048 for one expert, 64 attention heads with a head dimension of 192, 4 key and value heads for the global layers and 8 for the sliding-window layers, a vocabulary of 152,576 tokens, a maximum of 262,144 positions and untied embeddings. It agrees with the report on the layer count, the widths, the heads and the 262,144 positions, while the report states neither the vocabulary nor whether the input and output embeddings are tied. The key and value heads are therefore not one number, and the property takes one count, so `key-value-heads` is left empty. The activation, the normalization layer, the normalization placement and the residual connections are not stated in the report; they are read from the configuration, which gives `silu` as the hidden activation, and from the modelling code of the released weights, which computes the feed-forward blocks as a gated linear unit with the SiLU gate and places an RMSNorm before the attention and before the feed-forward block of every layer.
- The report places the 9 global layers as one after a first global block and then blocks of five sliding-window layers and one global layer, which does not add up to 48 layers; the configuration places them at layers 0, 5, 11, ..., 47 of 48. The note takes the pattern from the configuration, which describes the released weights.
- The report gives the batch size as 2,048 without a unit.
- The weights are released on Hugging Face under the MIT licence.
- The report's post-training paradigm, Multi-Teacher On-Policy Distillation, has no entry in the catalogue, so `post-training` is left empty; the model's teachers are its own domain-specialized checkpoints, so no released model is named under `distilled-from`.