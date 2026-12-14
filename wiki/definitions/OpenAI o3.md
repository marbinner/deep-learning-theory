---
type: definition
kind: object
family: trained-model
summary: "OpenAI's reasoning model of April 2025, which takes text and images, uses tools inside its chain of thought, and is described in a system card."
aliases: [o3]
axis: architecture
source: "[[OpenAI o3 System Card]]"
locator: "Sections 1 and 2"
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

**OpenAI o3** is a closed reasoning language model that OpenAI released on 16 April 2025, a model of the o-series: it is trained with large-scale reinforcement learning on chains of thought to think before it answers, and it takes text and images as input and calls tools — web browsing, Python, image and file analysis, image generation — inside its chain of thought ([[OpenAI o3 System Card]], Section 1; [[Introducing OpenAI o3 and o4-mini]], Introduction). The system card says that models of the o-series can produce a long internal chain of thought before responding, that through training they learn to refine their thinking process, try different strategies and recognize their mistakes, and that o3 was trained on diverse datasets of information that is publicly available on the internet, information that OpenAI partners with third parties to access, and information that its users or human trainers and researchers provide or generate ([[OpenAI o3 System Card]], Section 2); it says that the models can reason about OpenAI's safety policies in context when responding to potentially unsafe prompts, through deliberative alignment (Section 1). It reports that o3 and [[OpenAI o4-mini|o4-mini]] do not reach the High threshold of OpenAI's Preparedness Framework in biological and chemical, cybersecurity or AI self-improvement capability (Section 1).

```quote
OpenAI o3 and OpenAI o4-mini combine state-of-the-art reasoning with full tool capabilities — web browsing, Python, image and file analysis, image generation, canvas, automations, file search, and memory. These models excel at solving complex math, coding, and scientific challenges while demonstrating strong visual perception and analysis. The models use tools in their chains of thought to augment their capabilities; for example, cropping or transforming images, searching the web, or using Python to analyze data during their thought process.
```

## Remarks

- The system card is a safety document and not a technical report: it discloses no parameter count, no layer count, no width, no attention or feed-forward configuration, no vocabulary, no context length and no pretraining-token count, and no optimizer, learning-rate schedule, batch size or number format; it publishes no weights, no licence for them and no configuration file. Those properties are left empty rather than filled from anything the card does not state.
- The card names no algorithm of the catalogue for the post-training. It says that the o-series models are trained with large-scale reinforcement learning on chains of thought, and it names deliberative alignment as a training approach that teaches a model to reason through safety specifications; the catalogue has an entry for neither, so `post-training` is left empty.
- The release date is the date of the announcement and of the card, 16 April 2025, on which the announcement says ChatGPT Plus, Pro and Team users would see o3 in the model selector and that both models were available through the API ([[Introducing OpenAI o3 and o4-mini]], Access). The announcement's page now records that o3 and o4-mini are no longer available in ChatGPT and are deprecated in the API, and that o3-pro, a version of o3 designed to think longer, was made available on 10 June 2025; this entry is for o3 and not for that variant.
- The card reports o3 and o4-mini together, and most of its tables have a column for each. The capability results it reports, such as SWE-bench Verified and PaperBench, are Preparedness evaluations of the models under different scaffolds and elicitation methods (Sections 4.1 and 4.4), not a specification of the network.
- `reasoning-mode` is `always` because the card and the announcement describe the o-series models as trained to think before they answer and to produce a chain of thought before responding, and neither describes a mode in which o3 answers without one.
