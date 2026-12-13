---
type: definition
kind: object
family: trained-model
summary: "ByteDance Seed's open-weight 36-billion-parameter dense causal language model of August 2025, on Hugging Face as ByteDance-Seed/Seed-OSS-36B-Instruct, with a user-set thinking budget."
axis: architecture
source: "[[Seed-OSS Open-Source Models]]"
locator: "Introduction; News; Model Summary; Intended Use; Key Features; Thinking Budget; MODEL_CARD.md, Model Details, Training Data and Content Safety Measures"
# Release
developer: ByteDance Seed
released: "2025-08-20"
open-weights: true
license: Apache 2.0
modalities: text
config: https://huggingface.co/ByteDance-Seed/Seed-OSS-36B-Instruct/raw/main/config.json
# Size
parameters: 36151104512
active-parameters:
layers: 64
width: 5120
ffn-width: 27648
head-dimension: 128
attention-heads: 80
key-value-heads: 8
vocabulary: 155136
context-length: 524288
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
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
training-tokens: 1.2e13
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: Text from publicly available internet data, purchased data from external vendors and data generated in-house, with deduplication, desensitization, quality, CSAM and toxic-content filtering; the knowledge cutoff is July 2024.
# Post-training
post-training: "[[Proximal policy optimization]]"
reasoning-mode: switchable
distilled-from:
review: draft
---

**Seed-OSS-36B** is ByteDance Seed's open-weight, text-only causal transformer language model of August 2025, released under the Apache 2.0 licence in three 36-billion-parameter checkpoints: a base model, a base model without synthetic instruction data in its pretraining, and an instruction-tuned model. Each of its 64 blocks pairs [[Grouped-query attention]] — 80 query heads and 8 key and value heads of dimension 128 — with a [[SwiGLU]] feed-forward block of width 27,648, and normalizes with [[RMSNorm]]; [[RoPE]] with a base frequency of 10,000,000 positions the tokens, the vocabulary has 155,136 tokens, the context reaches 524,288 tokens, and the input and output embeddings are untied. It was pretrained on 12 trillion tokens with a knowledge cutoff of July 2024, and the instruction-tuned checkpoint is post-trained with supervised fine-tuning and reinforcement learning from human feedback with [[Proximal policy optimization|PPO]]. What is particular to the instruction-tuned model is a thinking budget that the user sets: it reasons inside a `seed:think` block, reports the budget it has used and has left at intervals, and is instructed to answer directly when the budget is zero.

```quote
Seed-OSS is a series of open-source large language models developed by ByteDance's Seed Team, designed for powerful long-context, reasoning, agent and general capabilities, and versatile developer-friendly features. Although trained with only 12T tokens, Seed-OSS achieves excellent performance on several popular open benchmarks. [...] Seed-OSS adopts the popular causal language model architecture with RoPE, GQA attention, RMSNorm and SwiGLU activation.
```

## Remarks

- The repository announces a technical report as "coming soon" and gives none, so the model card of the released weights is the source of the entry and there is no report to compare it with. The architectural numbers are those of the configuration file of the released weights, `config.json`; the base checkpoint `ByteDance-Seed/Seed-OSS-36B-Base` has an identical configuration.
- The configuration agrees with the card's Model Summary on the 64 layers, the hidden size of 5120, the 80 query and 8 key and value heads, the head size of 128, the SwiGLU activation, the RMSNorm, the RoPE base of 1e7 and the context; it gives exactly what the card rounds: a vocabulary of 155,136 tokens rather than 155K, and a context of 524,288 rather than 512K.
- `parameters` is the exact total of the safetensors record of the released Instruct checkpoint, 36,151,104,512 in bfloat16; the card states it as 36B. Every parameter acts on every token, so `active-parameters` is left empty, and the model has no mixture of experts: `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty.
- `activation` is SwiGLU as the card names it; the configuration's `hidden_act` is `silu`, which is the gate of the gated linear unit.
- The card says nothing of where the normalization stands relative to the sub-blocks, so `norm-placement` is left empty; and it does not name residual connections, so `connection` is left empty. The configuration has no key for a query-key normalization and sets `attention_bias: true`, and the card does not describe one, so `qk-norm` is left empty.
- `layer-pattern` is left empty: the card names grouped-query attention and no alternation of attention mechanisms over the layers.
- `training-tokens` is the 12 trillion tokens of the card's Introduction and `MODEL_CARD.md`; the card does not disclose the optimizer, the learning-rate schedule, the batch size or the number format of pretraining, so those properties are left empty, and it does not say whether the model is trained to predict more than the next token.
- `post-training` names [[Proximal policy optimization]] for the RLHF/PPO stage of `MODEL_CARD.md`; the card also names supervised fine-tuning, for which the wiki has no entry of the `rl-algorithm` or `loss` families, so it appears here and not in the property. The card does not name the model from which any checkpoint is distilled, so `distilled-from` is empty.
- `reasoning-mode` is switchable for the Instruct checkpoint, whose thinking budget runs from zero, a direct answer, to a length the user sets; the two base checkpoints are pretrained models, and the card describes the thinking budget for the instruction-tuned model. The entry describes the series, and the instruction-tuned checkpoint is the one the model card is dedicated to.
- `released` is the date of the release news and of `MODEL_CARD.md`, 20 August 2025, which is also the day the Hugging Face repository was created; the licence is Apache 2.0 from the card and the repository.
