---
type: definition
kind: object
family: trained-model
summary: "Anthropic's faster, lower-priced version of Claude Instant, released 9 August 2023 through the API, with gains in math, coding, reasoning and safety over Claude Instant 1.1; its weights were not released."
axis: architecture
source: "[[Claude Instant 1.2 announcement]]"
locator: "the announcement of 9 August 2023"
# Release
developer: Anthropic
released: "2023-08-09"
open-weights: no
license:
modalities: [text]
config:
# Size
parameters:
active-parameters:
layers:
width:
ffn-width:
head-dimension:
attention-heads:
key-value-heads:
vocabulary:
context-length:
tied-embeddings:
# Attention
token-mixer:
layer-pattern:
positional-encoding:
qk-norm:
# Feed-forward
activation:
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
data:
# Post-training
post-training:
reasoning-mode:
distilled-from:
variant-of: "[[Claude Instant]]"
review: draft
---

**Claude Instant 1.2** is a version of Claude Instant, Anthropic's faster, lower-priced yet still very capable model, available through the Anthropic API from 9 August 2023 ([[Claude Instant 1.2 announcement]]). The announcement of that day says the model incorporates the strengths of Claude 2 in real-world use cases and shows significant gains in key areas like math, coding, reasoning and safety: it generates longer, more structured responses, follows formatting instructions better, and shows improvements in quote extraction, multilingual capabilities and question answering ([[Claude Instant 1.2 announcement]]). It reports that Claude Instant 1.2 outperforms Claude Instant 1.1 on math and coding, with 58.7% on the Codex evaluation against 52.8% for the previous model and 86.7% on the GSM8K benchmark against 80.9%, and that it is safer, hallucinating less and being more resistant to jailbreaks in Anthropic's automated red-teaming evaluation ([[Claude Instant 1.2 announcement]]). The announcement publishes no weights and no licence, so `open-weights` is `no` and `license` is left empty; it states no architecture, size, context length, pretraining or post-training detail, so those properties are left empty.

```quote
Businesses working with Claude can now access our latest version of Claude Instant, version 1.2, available through our API. Claude Instant is our faster, lower-priced yet still very capable model, which can handle a range of tasks including casual dialogue, text analysis, summarization, and document comprehension.
```

## Remarks

- The announcement names the model "our latest version of Claude Instant, version 1.2", so `variant-of` names [[Claude Instant]], the entry of this family of which the model is a version. The announcement also names Claude Instant 1.1 as the model 1.2 outperforms on math and coding, but the wiki has no entry for Claude Instant 1.1 and no hub plans one, so nothing names it.
- The announcement says the model incorporates the strengths of Claude 2 but does not say how, naming no distillation, no fine-tuning and no other post-training procedure, so `distilled-from` and `post-training` are left empty. The July 2023 model card for Claude 2 says the earlier Claude models use a transformer architecture and are trained via unsupervised learning, RLHF and Constitutional AI, but it was published before this model and names no property of it, so nothing is filled from it ([[Claude 2 Model Card]]).
- The announcement publishes no weights and no licence, so `open-weights` is `no` and `license` is left empty. The page carries the publication date 9 August 2023 and says the model can be accessed through the API from that day, so `released` is that day.
- The announcement is a product page: it states no parameter count, architecture, layer or head counts, vocabulary size, context length, number of pretraining tokens, optimizer, schedule, batch size, precision, training data or post-training method, and it publishes no configuration file, so every property below the release group is left empty.
- The announcement names no modality: every task it lists — casual dialogue, text analysis, summarization and document comprehension — is a text task, so `modalities` is `[text]`. It says nothing about a reasoning mode, so `reasoning-mode` is left empty.