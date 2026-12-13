---
type: definition
kind: object
family: trained-model
summary: "Alibaba's Qwen team's 110-billion-parameter dense decoder-only language model of April 2024, the largest and first model above 100 billion parameters of the Qwen1.5 series."
axis: architecture
source: "[[Qwen1.5-110B model card]]"
locator: "Introduction; Model Details"
# Release
developer: "Alibaba's Qwen team"
released: "2024-04-25"
open-weights: true
license: Tongyi Qianwen License Agreement
modalities: text
config: https://huggingface.co/Qwen/Qwen1.5-110B/raw/main/config.json
# Size
parameters: 111209914368
active-parameters:
layers: 80
width: 8192
ffn-width: 49152
head-dimension: 128
attention-heads: 64
key-value-heads: 8
vocabulary: 151646
context-length: 32768
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern: GQA in all 80 layers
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
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 3e12
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data:
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Qwen1.5-110B** is Alibaba's Qwen team's dense decoder-only language model of April 2024, the largest of the Qwen1.5 series and its first model above 100 billion parameters ([[Qwen1.5-110B announcement]]), released with open weights as the base checkpoint `Qwen/Qwen1.5-110B`. Its 80 blocks have width 8,192, [[Grouped-query attention]] with 64 query heads and 8 key and value heads, a feed-forward block of width 49,152 with the [[SwiGLU]] activation, [[RMSNorm]] with pre-normalization, [[RoPE]] positions and the [[Residual connection]], and it supports a context of 32,768 tokens. What is particular to it is that it is the first model above 100 billion parameters of the series, that the beta release gave grouped-query attention only to it and the 32B model, and that it is multilingual across English, Chinese, French, Spanish, German, Russian, Korean, Japanese, Vietnamese and Arabic, among others; the Qwen team says that it did not change the pretraining and post-training recipes much from those of [[Qwen1.5-72B]] and attributes the improvement over that model to the larger size.

```quote
Qwen1.5 is the beta version of Qwen2, a transformer-based decoder-only language model pretrained on a large amount of data. [...] Qwen1.5 is a language model series including decoder language models of different model sizes. For each size, we release the base language model and the aligned chat model. It is based on the Transformer architecture with SwiGLU activation, attention QKV bias, group query attention, mixture of sliding window attention and full attention, etc. Additionally, we have an improved tokenizer adaptive to multiple natural languages and codes. For the beta version, temporarily we did not include GQA (except for 32B and 110B) and the mixture of SWA and full attention.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights. It gives 80 layers, a hidden size of 8192, 64 query heads, 8 key and value heads, a feed-forward width of 49,152, a maximum of 32,768 positions, a rotary base of 1,000,000, a vocabulary of 152,064 rows and untied input and output embeddings. The announcement ([[Qwen1.5-110B announcement]]) gives no architecture numbers beyond grouped-query attention and the 32K context, so the configuration is the source for every number.
- `parameters` is the exact number of weights in the released checkpoints, 111,209,914,368 in bfloat16, from the safetensors record of the [model card](https://huggingface.co/Qwen/Qwen1.5-110B); the card shows it as 111B, and the model's name and the announcement call it 110B. No source gives a count of the non-embedding parameters.
- `vocabulary` is the number of tokens of the tokenizer, 151,646: the tokenizer file of the released weights lists added tokens with indices up to 151,645, which gives 151,646 tokens, and the Qwen2 report says that its tokenizer, which follows Qwen's, has 151,643 regular tokens and 3 control tokens (Section 2.1). The configuration's `vocab_size` is 152,064, the number of rows of the padded embedding matrix, which is larger for distributed training.
- `head-dimension` is not a key of the configuration. It is the width of 8192 divided equally among the 64 query heads, 128; no source states it.
- `training-tokens` is the 3 trillion tokens that the Qwen2 report ([[yang2024qwen2]]) gives for the Qwen1.5 series (Section 3.1); the Qwen team says that it did not change the pretraining and post-training recipes much from those of [[Qwen1.5-72B]], and no source gives a separate count for the 110B model.
- `activation` is SwiGLU as the model card names it; the configuration's `hidden_act` is `silu`, which is the gate of the gated linear unit.
- `token-mixer` is grouped-query attention, as the announcement says and as the configuration's 8 key and value heads against 64 query heads show. The model card says that the beta release included grouped-query attention only for the 32B and 110B models.
- `layer-pattern` is grouped-query attention in all 80 layers with full attention: the model card says that the beta release did not include the mixture of sliding-window and full attention, and the configuration sets `use_sliding_window` to false. Its `sliding_window` of 32,768 and `max_window_layers` of 28 are then unused.
- `positional-encoding`, `normalization` and `norm-placement` are [[RoPE]], [[RMSNorm]] and pre-normalization: the configuration names them with `rope_theta` and `rms_norm_eps`, and the Qwen2 report says that Qwen2 follows Qwen in using RoPE and RMSNorm with pre-normalization (Section 2.2.1). The model card calls the architecture a Transformer decoder and does not name the normalization or the position encoding.
- `connection` is the standard [[Residual connection]] of the Transformer block that the model card names; no source of the model describes the connection separately.
- `qk-norm` is left empty: no source states that the queries and keys are normalized before their product, and the configuration has no key for it.
- The model is dense: it has no routed or shared experts and no routing, and every feed-forward block is dense, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty. `active-parameters` is left empty too, every parameter acting on every token.
- No source gives the optimizer, the learning-rate schedule, the batch size or the numerical precision of pretraining, so `optimizer`, `schedule`, `batch-size` and `precision` are left empty. The Qwen2 report gives no such values for the Qwen1.5 series either.
- `data` is left empty: the announcement says that the model is multilingual but describes no corpus, and the Qwen2 report says only that its own new corpus improves on the corpora of Qwen and Qwen1.5, without giving the composition of the Qwen1.5 corpus (Section 3.1).
- `multi-token-prediction` is left empty: no source states whether the model is trained to predict more than the next token, and the entry does not set it to false.
- The entry is the base checkpoint `Qwen/Qwen1.5-110B`. The announcement reports the Qwen1.5-110B-Chat model and says the post-training recipe was not changed much from Qwen1.5-72B, but it does not give the recipe in detail; the entry leaves `post-training`, `reasoning-mode` and `distilled-from` empty because it is the base checkpoint.
- `released` is 25 April 2024, the date of the announcement and the date the repository of the released weights was created. `license` is the title of the licence file of the repository, the Tongyi Qianwen License Agreement, which the card's metadata names `tongyi-qianwen`. `open-weights` is true: the weights are in the repository in bfloat16.
- [[Grouped-query attention]], [[SwiGLU]], [[RMSNorm]], [[RoPE]] and [[Residual connection]] are entries of the catalogue that the model is built from.
