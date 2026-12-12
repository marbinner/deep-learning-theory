---
type: definition
kind: object
family: trained-model
summary: "MiniMax's open-weight hybrid-attention mixture-of-experts language model of January 2025, with 456 billion parameters of which 45.9 billion act on each token and a context window of one million tokens in training."
axis: architecture
source: "[[minimax2025minimax]]"
locator: "Section 2"
# Release
developer: MiniMax
released: "2025-01-12"
open-weights: true
license: "MiniMax Model License"
modalities: text
config: https://huggingface.co/MiniMaxAI/MiniMax-Text-01/raw/main/config.json
# Size
parameters: 4.56e11
active-parameters: 4.59e10
layers: 80
width: 6144
ffn-width: 9216
head-dimension: 128
attention-heads: 64
key-value-heads: 8
vocabulary: 200064
context-length: 10240000
tied-embeddings: false
# Attention
token-mixer: ["[[Lightning attention]]", "[[Grouped-query attention]]"]
layer-pattern: "7 lightning : 1 full"
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[SiLU]]"
experts: 32
active-experts: 2
shared-experts: 0
routing: "[[Sparsely-gated mixture of experts]]"
dense-layers: 0
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: post
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer: "[[AdamW]]"
schedule: "[[Linear warmup]]"
batch-size: "16M to 128M tokens"
precision:
multi-token-prediction:
data: "Academic literature, books, web content and programming code, with a byte-level BPE vocabulary of 200K tokens"
# Post-training
post-training: ["[[Direct preference optimization]]", "[[Group relative policy optimization]]"]
reasoning-mode:
distilled-from:
review: draft
---

**MiniMax-Text-01** is a decoder-only hybrid-attention mixture-of-experts language model of MiniMax, released with open weights under the MiniMax Model License, with 456 billion parameters of which 45.9 billion act on each token. Its 80 blocks interleave two token mixers: a block with softmax attention follows every 7 lightning-attention blocks, each attention module has 64 heads of dimension 128, the softmax layers group their heads eight to one with [[Grouped-query attention]], and [[RoPE]] is applied to half of the head dimension. Every block is a mixture of experts with 32 routed experts, 2 of which act on each token, under a [[SiLU]] activation, and there are no shared experts; the blocks sit on a [[Residual connection]] with [[RMSNorm]] after it and a [[DeepNorm]] scaling of the residual branch, and the router carries a GShard-style auxiliary loss with a global token-dispatch strategy. The model was pretrained on academic literature, books, web content and code with [[AdamW]] — linear warmup to $2\times 10^{-4}$ over 500 iterations, a constant phase over 7.2T tokens, then the rate lowered to $1.3\times 10^{-4}$ for the next 3.2T tokens after anomalous gradient norms, then exponential decay to $3\times 10^{-5}$ over the last 1T tokens — and post-trained by supervised fine-tuning, offline [[Direct preference optimization]] and online reinforcement learning with a modified [[Group relative policy optimization]]; its context reaches 1 million tokens in training and extrapolates to 4 million tokens in inference.

```quote
The final MiniMax-Text-01 architecture integrates both linear attention and softmax attention mechanisms in a structured pattern. [...] a transformber block with softmax attention is positioned after every 7 transnormer blocks (Qin et al., 2022a) of linear attention, leading to a total of 80 layers. [...] The softmax attention layers employ Group Query Attention (GQA) (Ainslie et al., 2023) with a group size of 8. Rotary Position Embedding (RoPE) (Su et al., 2024) is applied to half of the attention head dimension, with a base frequency set to 10,000. The model’s hidden size is configured to 6144, and each layer incorporates 32 experts with a top-2 routing strategy. [...] In total, MiniMax-Text-01 compromises 456 billion parameters, of which 45.9 billion are activated for each processed token.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, which agrees with Section 2 of the report on the depth, the width, the query heads, the head dimension, the number of experts, the number of experts that act on a token and the width of one expert. Where the two differ, this entry follows the configuration, which describes the released weights: the configuration sets the RoPE base to 10,000,000, which the model card also states, whereas the report's architecture paragraph gives 10,000 — the long-context recipe of the report (Table 6) reaches 10M and keeps it through post-training, so the report's architecture paragraph seems to lag its own later text; the configuration sets the vocabulary to 200,064, where the report gives 200K; and the configuration sets the auxiliary-loss coefficient to 0.001, where the report gives 0.01.
- The configuration counts 456,089,655,296 parameters in total (454,844,733,440 in BF16 and 1,244,921,856 in F32, read from the Hugging Face API), and the report rounds this to 456 billion; the entry gives the report's figures. The report does not state the number of training tokens beyond the learning-rate schedule, nor the training precision, so those properties are left empty.
- The released safetensors files were first uploaded on 12 January 2025 (the repository's creation date on Hugging Face); the model licence in the repository names 15 January 2025 as the model release date. The entry gives the upload date.
- The report does not state that the feed-forward block is gated, so `activation` names the SiLU that the configuration's `hidden_act` field gives, in the same way as the DeepSeekMoE entry; the DeepSeek-V4 entries name [[SwiGLU]], the gated form, from their reports.
- The `routing` property names the planned entry [[Sparsely-gated mixture of experts]], which the Network components hub lists: the model has top-2 routing over 32 experts with a GShard-style auxiliary loss and a global token-dispatch strategy, and no shared experts, which the configuration's `shared_intermediate_size` field of 0 confirms. The `schedule` property takes a single link and names the warmup, which is the stage the schedule begins with; the schedule then holds the rate constant and decays it exponentially, and no entry of the `schedule` family describes the decay alone.
- The report describes the post-training as five stages: short-context supervised fine-tuning, extended-context training to 1,032,192 tokens, short-context [[Direct preference optimization]], long-context DPO at 1,032,192 tokens, and online reinforcement learning with a modified [[Group relative policy optimization]]; the `post-training` property names the two methods that have entries of the catalogue.
- Neither the report nor the configuration states a normalization of queries and keys before their product, nor whether the model is trained to predict more than the next token, nor whether it reasons at length before it answers, so those properties are left empty.