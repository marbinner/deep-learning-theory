---
type: definition
kind: object
family: trained-model
summary: "Alibaba's Qwen team's dense 32-billion-parameter language model of April 2025, the largest dense model of the Qwen3 series, with switchable thinking and non-thinking modes."
axis: architecture
source: "[[yang2025qwen3]]"
locator: "Section 2; Table 1"
# Release
developer: Alibaba's Qwen team
released: "2025-04"
open-weights: true
license: Apache 2.0
modalities: text
config: https://huggingface.co/Qwen/Qwen3-32B/raw/main/config.json
# Size
parameters: 32762123264
active-parameters:
layers: 64
width: 5120
ffn-width: 25600
head-dimension: 128
attention-heads: 64
key-value-heads: 8
vocabulary: 151936
context-length: 131072
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm: true
# Feed-forward
activation: "[[SwiGLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection:
# Pretraining
training-tokens: 3.6e13
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: Text in 119 languages and dialects, with coding, STEM, reasoning, books, multilingual and synthetic data, and text extracted from PDF documents
# Post-training
post-training: "[[Group relative policy optimization]]"
reasoning-mode: switchable
distilled-from:
review: draft
---

**Qwen3-32B** is Alibaba's Qwen team's dense decoder-only language model, the largest of the six dense models of the Qwen3 series, with 32,762,123,264 parameters in all. Its 64 blocks each hold [[Grouped-query attention]] with 64 query heads and 8 key and value heads of dimension 128, a feed-forward block of width 25,600 with the [[SwiGLU]] activation, and [[RMSNorm]] before each sub-block; the queries and keys are normalized before their product, and the input and output embeddings are untied. Its vocabulary has 151,936 tokens, and it was pretrained on 36 trillion tokens in three stages, the last of which raised the context length from 4,096 to 32,768 tokens. What is particular to it is its post-training, which runs in four stages—long chain-of-thought cold-start supervised fine-tuning, reasoning reinforcement learning with [[Group relative policy optimization|GRPO]], thinking mode fusion, and general reinforcement learning—so that one model answers either after a long chain of thought or directly, with a thinking budget that stops the reasoning at a length the user chooses; it is also one of the two teacher models from which the smaller Qwen3 models are distilled.

```quote
The Qwen3 series includes 6 dense models, namely Qwen3-0.6B, Qwen3-1.7B, Qwen3-4B, Qwen3-8B, Qwen3-14B, and Qwen3-32B, and 2 MoE models, Qwen3-30B-A3B and Qwen3-235B-A22B. [...] The architecture of the Qwen3 dense models is similar to Qwen2.5 (Yang et al., 2024b), including using Grouped Query Attention (GQA, Ainslie et al., 2023), SwiGLU (Dauphin et al., 2017), Rotary Positional Embeddings (RoPE, Su et al., 2024), and RMSNorm (Jiang et al., 2023) with pre-normalization. Besides, we remove QKV-bias used in Qwen2 (Yang et al., 2024a) and introduce QK-Norm (Dehghani et al., 2023) to the attention mechanism to ensure stable training for Qwen3.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights. It agrees with Table 1 of the report on the 64 layers, the 64 query heads and 8 key and value heads and the untied input and output embeddings, and it gives what Table 1 does not: a hidden size of 5120, a feed-forward width of 25600, a head dimension of 128, a vocabulary of 151,936 and a rotary base of 1,000,000. Where the report and the configuration disagree, the configuration describes the released weights: the report gives the vocabulary as 151,669 tokens (Section 2), and the configuration's `vocab_size` is 151,936.
- `context-length` is the 131,072 tokens that the model card of the released weights gives with YaRN and that Table 1 of the report gives as 128K; the native length is the 32,768 tokens to which pretraining extended the context (Section 3.2), and YaRN with dual chunk attention gives the four-fold increase during inference. The configuration's `max_position_embeddings` of 40960 is, as the model card says, a reserve of 32,768 tokens for outputs and 8,192 for prompts, and its `rope_scaling` is null.
- `parameters` is the number of weights in the released checkpoints, from the safetensors record of the model card, 32,762,123,264 in bfloat16. The model card states it as 32.8B and gives 31.2B without the embeddings, and Table 4 of the report rounds it to 32B.
- The model is dense: the feed-forward block of every layer holds no routed experts, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty, and `active-parameters` is left empty too, every parameter acting on every token. The report names no mixture of experts for this model.
- The head dimension is the configuration's `head_dim` of 128 and not the width divided by the number of query heads, which would give 80: the query and key projections of a layer are wider than the residual stream, 64 heads of dimension 128.
- `activation` is SwiGLU as the report names it; the configuration's `hidden_act` is `silu`, which is the gate of the gated linear unit. The report says that QK-Norm is added to the attention mechanism; the configuration itself has no key for it.
- The report does not state how the output of a block is connected to its input, so `connection` is left empty.
- `ffn-width` is the configuration's `intermediate_size` of 25600, the width of the single dense feed-forward block of each layer.
- The report gives no optimizer, learning-rate values, batch size or number format for pretraining, so those properties are empty; it says that scaling laws were used to predict an optimal learning rate and batch size for each model, and that the learning-rate decay is accelerated in the reasoning stage (Section 3.2). It also does not say whether the model is trained to predict more than the next token, so `multi-token-prediction` is empty.
- `data` follows Section 3.1: 36 trillion tokens in 119 languages and dialects, covering coding, STEM, reasoning, books, multilingual texts and synthetic data, with text recognized in PDF documents by Qwen2.5-VL and synthetic data from Qwen2.5, Qwen2.5-Math and Qwen2.5-Coder.
- `post-training` names GRPO, the algorithm of the reasoning reinforcement-learning stage (Section 4.2), which the report runs on 3,995 query-verifier pairs. The other stages are supervised fine-tuning, for the cold start (Section 4.1) and for thinking mode fusion (Section 4.3), and general reinforcement learning with rule-based, model-based and preference rewards (Section 4.4); the wiki has no entry for supervised fine-tuning as a method of post-training.
- `reasoning-mode` is switchable: the report fuses thinking and non-thinking modes into one model, with `/think` and `/no_think` flags and a thinking budget (Section 4.3).
- `distilled-from` is empty: Qwen3-32B is not distilled from another model but is one of the two teachers, with Qwen3-235B-A22B, from which the smaller models are distilled (Section 4.5).
- `released` is the month the weights were published, from the date the repository of the released weights was created; the report is dated 2025-05-14. The model card gives the Apache 2.0 licence, as the report's abstract does.
- The report describes the other Qwen3 models in the same series; each is a separate entry of the catalogue.
