---
type: definition
kind: object
family: trained-model
summary: "Cohere's open-weights 104-billion-parameter language model of April 2024, a decoder-only transformer trained for retrieval-augmented generation with citations and multi-step tool use."
axis: architecture
source: "[[Command R+ model card]]"
locator: "Model Summary; Model Details"
# Release
developer: "Cohere and Cohere Labs"
released: "2024-04"
open-weights: yes
license: "CC-BY-NC with an acceptable use addendum"
modalities: [text]
config: https://huggingface.co/CohereLabs/c4ai-command-r-plus/raw/main/config.json
# Size
parameters: 103810674688
active-parameters:
layers: 64
width: 12288
ffn-width: 33792
head-dimension: 128
attention-heads: 96
key-value-heads: 8
vocabulary: 256000
context-length: 131072
tied-embeddings: yes
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm: yes
# Feed-forward
activation: "[[SwiGLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization:
norm-placement:
connection:
# Pretraining
training-tokens:
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "Pre-training data additionally included 13 languages: Russian, Polish, Turkish, Vietnamese, Dutch, Czech, Indonesian, Ukrainian, Romanian, Greek, Hindi, Hebrew, Persian (Model Details)."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Command R Plus** is Cohere's open-weights language model of April 2024, a 104-billion-parameter auto-regressive transformer trained for retrieval-augmented generation with citations and for single-step and multi-step tool use. Its released weights hold 103,810,674,688 parameters in 64 blocks of width 12288, each block holding [[Grouped-query attention]] with 96 query heads and 8 key and value heads of dimension 128 under [[RoPE]] positional embeddings with a base of 75000000, query-key normalization and a pre-normalization [[Layer normalization (definition)]] before the attention and before the feed-forward block, whose [[SwiGLU]] gate is the SiLU activation and whose width is 33792; the input and output embeddings are shared, the vocabulary has 256000 tokens and the context extends to 131072 tokens, which the model card gives as 128K. The model was developed by Cohere and Cohere Labs and released under a CC-BY-NC licence with an acceptable use addendum. Its model card states that after pre-training it was aligned by supervised fine-tuning and preference training to human preferences for helpfulness and safety, and that it was trained with grounded generation, single-step tool use and multi-step tool use; it names no post-training algorithm of the catalogue, so `post-training` is empty.

```quote
Cohere Labs Command R+ is an open weights research release of a 104B billion parameter model with highly advanced capabilities, this includes Retrieval Augmented Generation (RAG) and tool use to automate sophisticated tasks. [...] Model Architecture: This is an auto-regressive language model that uses an optimized transformer architecture. After pretraining, this model uses supervised fine-tuning (SFT) and preference training to align model behavior to human preferences for helpfulness and safety.
```

## Remarks

- The parameter count is the exact total of the released safetensors files, read from the Hugging Face API for `CohereLabs/c4ai-command-r-plus` (103,810,674,688 in F16); the model card gives 104 billion parameters and the repository displays 104B. The repository is gated: its `config.json` and weights need an accepted licence agreement, and `config` gives the official file, which could not be read. The architectural numbers come from the configuration of the public 8-bit conversion `mlx-community/c4ai-command-r-plus-8bit`, made days after the release from `CohereForAI/c4ai-command-r-plus`: 64 layers, a width of 12288, a feed-forward width of 33792, 96 attention heads, 8 key-value heads, a vocabulary of 256000, `tie_word_embeddings` true, `use_qk_norm` true, `hidden_act` silu, `rope_theta` 75000000 and `model_max_length` 131072. Its total parameter count is the same 103,810,674,688 as the official repository's, which supports reading it as the configuration of the released weights.
- The head dimension is 128: the configuration's width of 12288 over 96 query heads. The model card gives the context length as 128K; the configuration's `model_max_length` gives 131072, and its `max_position_embeddings` is 8192, the position table of the released configuration rather than the context the model is made for.
- The token mixer, the positional encoding, the query-key normalization, the activation and the tied embeddings are read from that configuration and from the implementation that runs the `cohere` architecture, not from the model card, which says only that the model "uses an optimized transformer architecture". The card and the announcement name no attention mechanism, so `token-mixer` links [[Grouped-query attention]] for the 96 query heads over 8 key-value heads, and the announcement's 128k-token context window agrees with the configuration.
- The residual stream is a pre-normalization one: the implementation normalizes before the attention and before the feed-forward block and adds the residual around both, and the configuration's `layer_norm_eps` is 1e-5. The normalization itself subtracts the mean of its inputs, so it is [[Layer normalization (definition)]] and not [[RMSNorm]], although no source names it; the residual connection is the identity addition of a [[Residual connection]]. Neither is named by any source, so `normalization` and `connection` are left empty.
- The model card names no post-training algorithm of the catalogue: it says that the model was aligned by supervised fine-tuning and preference training, and that grounded generation, single-step tool use and multi-step tool use were trained in by a mixture of supervised fine-tuning and preference fine-tuning, but it names no algorithm, so `post-training` is empty.
- No source states the number of pre-training tokens, the optimizer, the schedule, the batch size or the training precision, so those properties are empty; the card lists the 10 languages the model is evaluated in and the 13 further languages of its pre-training data, and `data` records the latter as the card states it.
- The card reports Open LLM leaderboard results (an average of 74.6) but gives no training compute; it also links a newer version of the model, `c4ai-command-r-plus-08-2024`, which this entry does not cover.