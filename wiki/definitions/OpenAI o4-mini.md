---
type: definition
kind: object
family: trained-model
summary: "OpenAI's smaller reasoning model of April 2025, trained with reinforcement learning on chains of thought, which takes text and images and calls tools."
axis: architecture
source: "[[OpenAI o3 System Card]]"
locator: "Section 1"
# Release
developer: OpenAI
released: "2025-04-16"
open-weights: no
license:
modalities: [text, image]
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
data: "Diverse datasets, including information that is publicly available on the internet, information that OpenAI partners with third parties to access, and information that its users or human trainers and researchers provide or generate"
# Post-training
post-training:
reasoning-mode: always
distilled-from:
review: draft
---

**OpenAI o4-mini** is a closed reasoning language model that OpenAI released on 16 April 2025, a smaller model of the o-series: it is trained with large-scale reinforcement learning on chains of thought to think before it answers, it takes text and images as input, and it calls tools — web browsing, Python, image and file analysis, image generation — inside its chain of thought ([[OpenAI o3 and o4-mini System Card]], Section 1; [[Introducing OpenAI o3 and o4-mini]], What's changed). The announcement describes it as optimized for fast, cost-efficient reasoning, as the best-performing benchmarked model on AIME 2024 and 2025, and as supporting significantly higher usage limits than o3 ([[Introducing OpenAI o3 and o4-mini]], What's changed). The system card reports that o4-mini underperforms o1 and o3 on its PersonQA hallucination evaluation, which it expects because smaller models have less world knowledge and tend to hallucinate more, and that smaller reasoning models like o4-mini tend to have lower accuracy on ambiguous questions ([[OpenAI o3 and o4-mini System Card]], Sections 3.3 and 3.6). Neither source discloses a parameter count, a layer, width, attention or feed-forward configuration, a vocabulary, the model's context length or a number of pretraining tokens, nor an optimizer, learning-rate schedule, batch size or number format, and neither publishes weights, a licence for them or a configuration file.

```quote
OpenAI o3 and OpenAI o4-mini combine state-of-the-art reasoning with full tool capabilities — web browsing, Python, image and file analysis, image generation, canvas, automations, file search, and memory. These models excel at solving complex math, coding, and scientific challenges while demonstrating strong visual perception and analysis. The models use tools in their chains of thought to augment their capabilities; for example, cropping or transforming images, searching the web, or using Python to analyze data during their thought process.
```

## Remarks

- The system card is a safety document and not a technical report: it states no parameter count, no number of layers, width, attention heads or feed-forward configuration, no vocabulary, no context length and no number of pretraining tokens, and no optimizer, learning-rate schedule, batch size or number format, and it publishes no weights, no licence for them and no configuration file. Those properties are left empty rather than filled from anything the card does not state.
- The card reports o3 and o4-mini together, and most of its tables have a column for each; this entry is for o4-mini alone and not for the `o4-mini-high` variant that ChatGPT offered beside it ([[Introducing OpenAI o3 and o4-mini]], Access).
- `post-training` is left empty: the card says that the o-series models are trained with large-scale reinforcement learning on chains of thought, and the announcement says that both models were trained to use tools through reinforcement learning, but neither names an algorithm of the `rl-algorithm` or `loss` family ([[OpenAI o3 and o4-mini System Card]], Section 1; [[Introducing OpenAI o3 and o4-mini]], Continuing to scale reinforcement learning).
- `reasoning-mode` is `always` because the card says that models in the o-series produce a long internal chain of thought before responding, and the announcement describes the o-series as trained to think for longer before responding and reports evaluations at high reasoning-effort settings, similar to the `o4-mini-high` variant in ChatGPT; neither source describes a setting in which o4-mini answers without a chain of thought ([[OpenAI o3 and o4-mini System Card]], Section 2; [[Introducing OpenAI o3 and o4-mini]], What's changed).
- `modalities` lists text and image: the announcement says the models can integrate images directly into their chain of thought, and the card evaluates multimodal refusals and vision vulnerabilities for o3 and o4-mini ([[Introducing OpenAI o3 and o4-mini]], Thinking with images; [[OpenAI o3 and o4-mini System Card]], Sections 3.4 and 3.4.1).
- `open-weights` is `no` because the announcement gives access through ChatGPT and the Chat Completions and Responses APIs and the card publishes no weights; neither source offers the weights for download, and neither names a licence for them or a configuration file ([[Introducing OpenAI o3 and o4-mini]], Access).
- `released` is 16 April 2025, the date of the announcement and of the card. The announcement says that ChatGPT Plus, Pro and Team users would see o3, o4-mini and o4-mini-high in the model selector starting that day and that Free users could try o4-mini by selecting "Think", and that both models were available to developers through the Chat Completions and Responses APIs; its page now records that o3 and o4-mini are no longer available in ChatGPT and are deprecated in the API ([[Introducing OpenAI o3 and o4-mini]], Access).
- The only context length either source gives is the 256k that the announcement says the SWE-bench evaluation used, which is an evaluation setting and not the context length of the model; `context-length` is therefore left empty ([[Introducing OpenAI o3 and o4-mini]], footnotes).
