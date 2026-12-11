---
type: definition
kind: object
family: trained-model
summary: "MiniMax's open-weight 456-billion-parameter hybrid-attention reasoning model of June 2025, with lightning attention in seven of every eight blocks and a context of one million tokens."
axis: architecture
source: "[[minimax2025scaling]]"
locator: "Section 1"
# Release
developer: "MiniMax"
released: "2025-06-16"
open-weights: yes
license: "Apache 2.0"
modalities: [text]
config: https://huggingface.co/MiniMaxAI/MiniMax-M1-80k/raw/main/config.json
# Size
parameters: 456000000000
active-parameters: 45900000000
layers: 80
width: 6144
ffn-width: 9216
head-dimension: 128
attention-heads: 64
key-value-heads: 8
vocabulary: 200064
context-length: 1000000
tied-embeddings: no
# Attention
token-mixer: ["[[Lightning attention]]", "[[Grouped-query attention]]"]
layer-pattern: "7 lightning : 1 full attention"
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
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
training-tokens: 7.5e12
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "A curated, reasoning-intensive corpus of web and PDF text, with natural question-answer pairs extracted without synthetic data, semantic deduplication, and the proportion of STEM, code, book and reasoning data raised to 70% (Section 2.1)."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**MiniMax-M1** is MiniMax's open-weight reasoning language model of June 2025, a language model with a hybrid mixture-of-experts architecture built on [[MiniMax-Text-01]]: 456 billion parameters in total, 45.9 billion of them active on each token, in 80 blocks of width 6144, with 32 routed experts in each feed-forward block, 2 of them active on each token, and a feed-forward width of 9216. Seven blocks of every eight use [[Lightning attention]], a linear attention, and the eighth uses softmax attention with grouped queries ([[Grouped-query attention]]): 64 query heads of dimension 128 and 8 key-value heads, with [[RoPE]] on half of each head. Each block uses [[RMSNorm]] in post-normalization and a [[Residual connection]], and its feed-forward blocks use the gated [[SwiGLU]] activation. The model is made for a context of 1 million tokens and generation of up to 80,000 tokens, and it was continually pretrained on 7.5 trillion tokens from a reasoning-intensive corpus, then post-trained by supervised fine-tuning on long chain-of-thought data and reinforcement learning with [[CISPO]], which clips the importance-sampling weight rather than the token update.

```quote
We introduce MiniMax-M1, a reasoning model with a hybrid Mixture-of-Experts (MoE) architecture and Lightning Attention (Qin et al., 2024b), an I/O-aware implementation of a linear attention variant (Qin et al., 2022a). MiniMax-M1 is developed based on our previous MiniMax-Text-01 (MiniMax et al., 2025) model, and comprises 456 billion parameters in total, with 45.9 billion activations and 32 experts. In our attention design, a transformer block with softmax attention follows every seven transnormer blocks (Qin et al., 2022a) with lightning attention. [...] Furthermore, owing to its lightning attention mechanism and in line with MiniMax-Text-01, our M1 model natively supports a context length of up to 1 million tokens – eight times the context size of DeepSeek R1 and an order of magnitude greater than all open-weight LRMs available to date.
```

## Remarks

- The entry describes the released MiniMax-M1-80k checkpoint, the one the plan names; the report also releases a 40K version, MiniMax-M1-40k, which is an intermediate phase of the same training run (Abstract, Section 5). The configuration file and the licence are those of the 80K checkpoint, from its model card at https://huggingface.co/MiniMaxAI/MiniMax-M1-80k.
- The architectural numbers are read from the published configuration file, which describes the released weights: 80 layers (`num_hidden_layers`), a hidden size of 6144 (`hidden_size`), a feed-forward width of 9216 (`intermediate_size`), 64 query heads (`num_attention_heads`), 8 key-value heads (`num_key_value_heads`), a head dimension of 128 (`head_dim`), 32 experts (`num_local_experts`), 2 active experts (`num_experts_per_tok`), a vocabulary of 200064 (`vocab_size`), and no shared expert (`shared_intermediate_size` is 0). The report gives the same total and active parameter counts, the 7:1 attention pattern, the 32 experts and the 1-million-token context (Section 1); the 80 layers are from the configuration.
- The configuration has 8 key-value heads against 64 query heads, so the softmax-attention blocks share each key and value head among eight query heads, which is [[Grouped-query attention]]; it sets a head dimension of 128 and a rotary dimension of 64, and the entry records the positional encoding as [[RoPE]]. Its `max_position_embeddings` of 10,240,000 is the length of the rotary cache, not a context length: the report and the model card state the context of 1 million tokens.
- The configuration names `silu` as `hidden_act`, and the published modeling code applies it in a gated feed-forward layer, which is the [[SwiGLU]] activation; the entry records the activation as SwiGLU for that reason.
- The router is the top-2 softmax gate with an auxiliary balancing loss that [[Sparsely-gated mixture of experts]] describes; the configuration sets the router jitter noise to 0 and the auxiliary-loss coefficient to 0.001, and the report says the coefficient was decreased for the continual pretraining (Section 2.1).
- The pretraining numbers are those of the continual-pretraining stage: the report continues training MiniMax-Text-01 on 7.5 trillion tokens, with a constant learning rate of $8 \times 10^{-5}$ for the first 2.5 trillion and a decay to $8 \times 10^{-6}$ over the remaining 5 trillion (Section 2.1). The report does not state a warmup, an optimizer, a batch size or a total that includes the pretraining of MiniMax-Text-01, so the optimizer, batch size and precision are left empty. The `schedule` property is also left empty: the report states a constant learning rate for the first 2.5 trillion tokens and a decay over the remaining 5 trillion, with no warmup stage, and the closest schedule entry of the catalogue, `Warmup-stable-decay`, begins with a warmup that the report does not state.
- Post-training is supervised fine-tuning on long chain-of-thought data followed by reinforcement learning with CISPO (Section 2.2, Section 3.1). Neither supervised fine-tuning nor CISPO has an entry in the `rl-algorithm` or `loss` families of the catalogue, so the `post-training` property is left empty and the methods are described here.
- The report does not say whether reasoning can be switched off, so `reasoning-mode` is left empty. It also does not state a pretraining optimizer, a batch size, a training precision or a multi-token-prediction objective, and those properties are left empty.
