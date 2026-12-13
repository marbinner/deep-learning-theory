---
type: definition
kind: object
family: trained-model
summary: "OpenAI's small, cost-efficient reasoning model of January 2025, optimized for STEM reasoning and trained with reinforcement learning on chains of thought."
axis: architecture
source: "[[OpenAI o3-mini System Card]]"
locator: "Section 2"
# Release
developer: OpenAI
released: "2025-01-31"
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
data: "Diverse datasets, including a mix of publicly available data and custom datasets developed in-house"
# Post-training
post-training:
reasoning-mode: always
distilled-from:
review: draft
---

**OpenAI o3-mini** is a closed reasoning language model that OpenAI released on 31 January 2025 as the newest and most cost-efficient model in its reasoning series ([[OpenAI o3-mini]], opening section); it is trained with large-scale reinforcement learning to reason using a chain of thought, and the system card describes it, similarly to OpenAI o1-mini, as a faster model that is particularly effective at coding ([[OpenAI o3-mini System Card]], Sections 1 and 2). The announcement says it is optimized for STEM reasoning, with particular strength in science, mathematics and coding, and that it does not support vision capabilities ([[OpenAI o3-mini]], opening section and "Fast, powerful, and optimized for STEM reasoning"). The announcement says that it is OpenAI's first small reasoning model to support function calling, Structured Outputs and developer messages, and that developers can choose between three reasoning-effort options — low, medium and high ([[OpenAI o3-mini]], opening section). It says that o3-mini would replace OpenAI o1-mini in the model picker ([[OpenAI o3-mini]], opening section).

```quote
OpenAI o3-mini is the latest model in this series. Similarly to OpenAI o1-mini, it is a faster model that is particularly effective at coding. We also plan to allow users to use o3-mini to search the internet and summarize the results in ChatGPT.
```

## Remarks

- Neither source is a technical report: the system card and the announcement state no parameter count, no number of layers, width, attention heads or feed-forward configuration, no vocabulary, no context length and no number of pretraining tokens, and no optimizer, learning-rate schedule, batch size or number format; they publish no weights, no licence for them and no configuration file. Every property of the size, attention, feed-forward, residual-stream and pretraining groups except `data` is therefore left empty rather than filled from anything the sources state ([[OpenAI o3-mini System Card]], Sections 2 and 3; [[OpenAI o3-mini]], opening section).
- `released` is 31 January 2025, the date of the announcement and of the system card, on which the announcement says o3-mini was available in ChatGPT and to API users in usage tiers 3–5 ([[OpenAI o3-mini]]). The announcement's page now records that o3-mini is deprecated in the API, and that ChatGPT access reflects the January 2025 launch.
- `open-weights` is `no`: the announcement gives access through ChatGPT and the API, and neither the announcement nor the system card publishes the weights, a licence for them or a configuration file ([[OpenAI o3-mini]]; [[OpenAI o3-mini System Card]], Sections 2 and 3).
- `modalities` lists text only: the announcement says that o3-mini does not support vision capabilities and directs developers to OpenAI o1 for visual reasoning tasks ([[OpenAI o3-mini]], opening section).
- `data` is what the system card states of the pretraining data: diverse datasets, including a mix of publicly available data and custom datasets developed in-house, filtered for quality, personal information and harmful or sensitive content ([[OpenAI o3-mini System Card]], Section 2). No proportions or token counts are given.
- `reasoning-mode` is `always`: the card describes the o-series models as producing a chain of thought before responding, and the announcement offers low, medium and high reasoning effort but no setting in which o3-mini answers without a chain of thought ([[OpenAI o3-mini System Card]], Sections 1 and 2; [[OpenAI o3-mini]], opening section).
- `post-training` is left empty: the system card says that the o-series is trained with large-scale reinforcement learning to reason using a chain of thought, and the announcement names deliberative alignment as one of the key techniques for safe responses, but neither names an algorithm of the `rl-algorithm` or `loss` family ([[OpenAI o3-mini System Card]], Sections 1 and 2; [[OpenAI o3-mini]], Safety).
- `variant-of` is left empty: the hub's line calls o3-mini "the small o3 model", but neither source calls it a version of [[OpenAI o3]]; the card calls it the latest model in the o-series, and the announcement says it would replace OpenAI o1-mini in the model picker ([[OpenAI o3-mini System Card]], Section 2; [[OpenAI o3-mini]], opening section).
- The entry is for o3-mini and not for `o3-mini-high`, the higher-intelligence version that the announcement says paid ChatGPT users could select in the model picker ([[OpenAI o3-mini]], opening section).