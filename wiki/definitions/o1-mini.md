---
type: definition
kind: object
family: trained-model
summary: "OpenAI's smaller, cost-efficient reasoning model of September 2024, optimized for STEM reasoning during pretraining and trained with the same reinforcement-learning pipeline as OpenAI o1."
axis: architecture
source: "[[openai2024o1]]"
locator: "Section 2"
variant-of: "[[OpenAI o1]]"
# Release
developer: OpenAI
released: "2024-09-12"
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
data: "A mix of publicly available data (web data, open-source datasets, reasoning data and scientific literature), proprietary data accessed through partnerships (paywalled content, specialized archives and other domain-specific datasets), and custom datasets developed in-house"
# Post-training
post-training:
reasoning-mode: always
distilled-from:
review: draft
---

**OpenAI o1-mini** is a smaller, cost-efficient reasoning language model of the OpenAI o1 series that OpenAI released on 12 September 2024: the system card calls it a faster version of OpenAI o1 that is particularly effective at coding ([[openai2024o1]], Section 2), and the announcement describes it as a smaller model optimized for STEM reasoning during pretraining that, after training with the same high-compute reinforcement-learning pipeline as o1, achieves comparable performance on many useful reasoning tasks while being significantly more cost efficient ([[OpenAI o1-mini]], Optimized for STEM Reasoning). Both models of the family were pre-trained on diverse datasets — public data, proprietary data from partnerships and custom datasets developed in-house — and the announcement says o1-mini is trained using the same alignment and safety techniques as o1-preview ([[openai2024o1]], Section 2; [[OpenAI o1-mini]], Safety). The sources state no number of parameters, no architectural configuration, no context length and no number of training tokens, and neither publishes weights, a licence or a configuration file, so this entry holds the release and training facts the sources state and none of the architectural ones.

```quote
The o1 large language model family is trained with reinforcement learning to perform complex reasoning. [...] OpenAI o1-mini is a faster version of this model that is particularly effective at coding. Through training, the models learn to refine their thinking process, try different strategies, and recognize their mistakes.
```

## Remarks

- The system card is a safety report and not a technical report: it states no parameter count, no number of layers, width, attention heads or feed-forward configuration, no context length, no vocabulary, no number of pretraining tokens, and no optimizer, learning-rate schedule, batch size or number format for o1-mini; every property of the size, attention, feed-forward, residual-stream and pretraining groups except `data` is therefore left empty rather than filled from anything the sources state ([[openai2024o1]], Sections 2 and 3; [[OpenAI o1-mini]], Optimized for STEM Reasoning).
- `released` is 12 September 2024, the date of the announcement, which says "Today, we are launching o1-mini to tier 5 API users at a cost that is 80% cheaper than OpenAI o1-preview"; ChatGPT Plus, Team, Enterprise and Edu users could use it as an alternative to o1-preview. The announcement's page now records that o1-mini has been retired from the API ([[OpenAI o1-mini]]).
- `open-weights` is `no`: the announcement gives access through the API and ChatGPT, and neither the announcement nor the system card publishes the weights, a licence for them or a configuration file ([[OpenAI o1-mini]]; [[openai2024o1]], Section 3).
- `modalities` lists text only: the system card says that o1-preview and o1-mini are not able to natively accept image inputs, and the announcement says that OpenAI planned to experiment with extending the model to other modalities outside of STEM ([[openai2024o1]], Section 4.1.1; [[OpenAI o1-mini]], Limitations and What's Next).
- `variant-of` names [[OpenAI o1]]: the system card calls o1-mini a faster version of this model, and the announcement says it was trained with the same high-compute reinforcement-learning pipeline as o1 ([[openai2024o1]], Section 2; [[OpenAI o1-mini]], Optimized for STEM Reasoning).
- `reasoning-mode` is `always`: the card describes the whole o1 family as trained with reinforcement learning to perform complex reasoning, with the models producing a chain of thought before responding, and neither source describes a mode in which o1-mini answers without one ([[openai2024o1]], Section 2).
- `post-training` is left empty: the announcement says o1-mini was trained with the same high-compute reinforcement-learning pipeline as o1 and with the same alignment and safety techniques as o1-preview, but neither source names an algorithm of the `rl-algorithm` or `loss` family ([[OpenAI o1-mini]], Optimized for STEM Reasoning and Safety).
- `data` is what the card states of the pretraining data of o1 and o1-mini (Section 2): public data, proprietary data from partnerships and in-house datasets, filtered to reduce personal information and to keep out harmful or sensitive content. No proportions or token counts are given.
- The announcement reports that, due to its specialization on STEM reasoning, o1-mini's factual knowledge on non-STEM topics is comparable to small LLMs such as GPT-4o mini, and that it is not preferred to GPT-4o in language-focused domains ([[OpenAI o1-mini]], Limitations and What's Next).