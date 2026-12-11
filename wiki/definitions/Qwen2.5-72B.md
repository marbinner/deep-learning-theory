---
type: definition
kind: object
family: trained-model
summary: "Alibaba's Qwen team's 72-billion-parameter dense decoder-only language model of September 2024, released with open weights and trained on 18 trillion tokens."
axis: architecture
source: "[[qwen2024qwen2]]"
locator: "Section 2; Table 1"
# Release
developer: "Alibaba's Qwen team"
released: "2024-09"
open-weights: true
license: Qwen
modalities: text
config: https://huggingface.co/Qwen/Qwen2.5-72B/raw/main/config.json
# Size
parameters: 7.27e10
active-parameters:
layers: 80
width: 8192
ffn-width: 29568
head-dimension: 128
attention-heads: 64
key-value-heads: 8
vocabulary: 151665
context-length: 131072
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: ["[[RoPE]]", "[[YaRN]]"]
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
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 1.8e13
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "A high-quality multilingual corpus focused on knowledge, coding and mathematics, filtered and rebalanced across domains, with synthetic data and data from Qwen2.5-Math and Qwen2.5-Coder"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Qwen2.5-72B** is the 72-billion-parameter dense decoder-only language model of Alibaba's Qwen2.5 series, released with open weights as a base model and pretrained on 18 trillion tokens. Its 80 blocks use [[Grouped-query attention]] with 64 query heads and 8 key and value heads, a feed-forward block with [[SwiGLU]] of width 29,568, and [[RMSNorm]] before each sub-layer; positions enter through [[RoPE]] and are extended to 131,072 tokens with [[YaRN]] and Dual Chunk Attention, the input and output embeddings are untied, and attention carries a query, key and value bias. It is the largest of the seven open-weight dense sizes of the series, and its instruction-tuned counterpart is post-trained by supervised fine-tuning on over a million examples, offline direct preference optimization and online group relative policy optimization.

```quote
Basically, the Qwen2.5 series include dense models for opensource, namely Qwen2.5-0.5B / 1.5B / 3B / 7B / 14B / 32B / 72B, and MoE models for API service, namely Qwen2.5-Turbo and Qwen2.5-Plus. [...] For dense models, we maintain the Transformer-based decoder architecture (Vaswani et al., 2017; Radford et al., 2018) as Qwen2 (Yang et al., 2024a). The architecture incorporates several key components: Grouped Query Attention (GQA, Ainslie et al., 2023) for efficient KV cache utilization, SwiGLU activation function (Dauphin et al., 2017) for non-linear activation, Rotary Positional Embeddings (RoPE, Su et al., 2024) for encoding position information, QKV bias (Su, 2023) in the attention mechanism and RMSNorm (Jiang et al., 2023b) with pre-normalization to ensure stable training.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, which gives a hidden size of 8192, 80 layers, 64 query heads, 8 key and value heads, a feed-forward width of 29,568, a vocabulary of 152,064 tokens, 131,072 positions, a rotary base of 1,000,000 and untied input and output embeddings. It agrees with Table 1 of the report on the depth, the query and key-value heads, the untied embeddings and the context length, and it gives the width and feed-forward width that Table 1 does not list.
- The configuration gives no head dimension; its hidden size of 8192 over 64 query heads gives 128.
- The report calls the model a 72B model, and Table 1 gives only that label. The [model card](https://huggingface.co/Qwen/Qwen2.5-72B) of the released weights counts 72.7B parameters in all and 70.0B non-embedding parameters; the entry takes the total, and leaves `active-parameters` empty because every parameter of a dense model acts on a token, as the other dense entries do.
- The report gives a vocabulary of 151,643 regular tokens plus 22 control tokens (Section 2), 151,665 in all, which the tokenizer file of the released weights confirms; the configuration's `vocab_size` is 152,064, the number of rows of the padded embedding matrix, so the entry takes the tokenizer count.
- The report gives no release date. The citation block of the [model card](https://huggingface.co/Qwen/Qwen2.5-72B) gives September 2024, and its front matter gives the licence as `license_name: qwen`; Table 1 of the report also lists the Qwen licence.
- The report gives the pre-training data and the 18 trillion tokens but not the optimizer, the learning-rate schedule, the batch size or the numerical precision of the 72B run, so those properties are left empty. It describes the scaling laws that set the batch size and learning rate but does not give the values chosen (Section 3.2).
- Positions are extended with YaRN and Dual Chunk Attention to 131,072 tokens (Section 3.3); the released configuration sets the rotary base to 1,000,000 and has no `rope_scaling` entry, so the entry names [[RoPE]] and the planned [[YaRN]] and says here how the two stand to the released file.
- The entry is the base checkpoint `Qwen/Qwen2.5-72B`. The report's supervised fine-tuning, direct preference optimization and group relative policy optimization describe the instruction-tuned models, so `post-training`, `reasoning-mode` and `distilled-from` are left empty for this checkpoint.
- The model is dense: it has no routed experts, no shared experts and no routing, and every feed-forward block is dense, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty.
- The report calls the architecture the Transformer decoder and lists its components without separately naming the residual connection; the entry records the standard [[Residual connection]] of that architecture.
- No source states a query-key normalization, so `qk-norm` is left empty. The report does not mention multi-token prediction, so `multi-token-prediction` is left empty rather than set to false.
- [[SwiGLU]] and [[YaRN]] are planned entries of the catalogue and are linked; Dual Chunk Attention has no entry and is named here.
