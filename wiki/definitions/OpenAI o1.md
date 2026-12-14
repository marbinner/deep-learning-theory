---
type: definition
kind: object
family: trained-model
summary: "OpenAI's reasoning model, announced in September 2024 and described in the system card of December 2024, trained with large-scale reinforcement learning to produce a long chain of thought before it answers."
aliases: [o1, o1-preview]
axis: architecture
source: "[[openai2024o1]]"
locator: "Sections 1, 2 and 4.1.1"
# Release
developer: OpenAI
released: "2024-09-12"
open-weights:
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
data: "A mix of publicly available data (web data, open-source datasets, reasoning data and scientific literature), proprietary data accessed through partnerships (paywalled content, specialized archives and other domain-specific datasets), and custom datasets developed in-house"
# Post-training
post-training:
reasoning-mode: always
distilled-from:
review: draft
---

**OpenAI o1** is a large language model of the OpenAI o1 series, trained with large-scale reinforcement learning to reason using chain of thought: it thinks before it answers, producing a long chain of thought before responding to the user ([[openai2024o1]], Sections 1 and 2). Through training the model learns to refine its thinking process, try different strategies, and recognize its mistakes, which also lets the o1 models follow OpenAI's guidelines and model policies ([[openai2024o1]], Sections 1 and 2); the card says the models reason about OpenAI's safety policies in context when responding to potentially unsafe prompts, through deliberative alignment ([[openai2024o1]], Section 1). The system card states no number of parameters, no architectural configuration, no context length and no numbers of training tokens, and neither the system card nor the announcement states whether the weights can be downloaded or names a configuration file, so this entry holds the release and training facts the sources state and none of the architectural ones.

```quote
The o1 model series is trained with large-scale reinforcement learning to reason using chain of thought. [...] our models can reason about our safety policies in context when responding to potentially unsafe prompts, through deliberative alignment [...] The o1 large language model family is trained with reinforcement learning to perform complex reasoning. o1 thinks before it answers—it can produce a long chain of thought before responding to the user. OpenAI o1 is the next model in this series (previously OpenAI o1-preview), while OpenAI o1-mini is a faster version of this model that is particularly effective at coding. Through training, the models learn to refine their thinking process, try different strategies, and recognize their mistakes.
```

## Remarks

- The card is a safety report and not a technical report: it states no parameter count, no number of layers, width, attention heads or feed-forward configuration, no context length, no vocabulary, no number of pretraining tokens, and no optimizer, learning-rate schedule, batch size or number format. Every property of the size, attention, feed-forward, residual-stream and pretraining groups except `data` is therefore left empty rather than filled from anything the sources state ([[openai2024o1]], Sections 2 and 3).
- The model was announced on 12 September 2024 as an early version, `o1-preview`, for use in ChatGPT and by trusted API users ([[Learning to reason with LLMs]]); the release date in `released` is that of the announcement, and the system card of December 5, 2024 describes the `o1-dec5-release` checkpoint (its Section 3 names an `o1-dec5-release` checkpoint and a footnote says an improved o1 was launched on December 17, 2024). The announcement and the card together say that OpenAI released the model as a service, and neither source states whether its weights can be downloaded, so `open-weights` is left empty (the family leaves out a property a developer has not disclosed) and no licence or configuration file is named.
- The card evaluates refusals for multimodal inputs of combined text and image content and says that o1-preview and o1-mini cannot natively accept image inputs, so `modalities` lists text and image for o1. The announcement likewise reports o1 scoring on MMMU "with its vision perception capabilities enabled" ([[Learning to reason with LLMs]]).
- `reasoning-mode` is `always`: the model produces a chain of thought before answering ([[openai2024o1]], Section 2); OpenAI surfaces CoT summaries to users in ChatGPT ([[openai2024o1]], Section 4.3.2), and the announcement says it shows a model-generated summary of the chain of thought rather than the raw chain ([[Learning to reason with LLMs]]); the card names no setting or switch that answers without one.
- The card describes the post-training as large-scale reinforcement learning and as deliberative alignment, and says that o1 was supervised to follow the instruction hierarchy (Section 4.2), but it names no algorithm of the rl-algorithm or loss family, so `post-training` is left empty.
- `data` is what the card states of the pretraining data of o1 and o1-mini (Section 2): public data, proprietary data from partnerships and in-house datasets, filtered to reduce personal information and to keep out harmful or sensitive content. No proportions or token counts are given.
- The announcement says that performance "consistently improves with more reinforcement learning (train-time compute) and with more time spent thinking (test-time compute)", and that its large-scale reinforcement learning algorithm "teaches the model how to think productively using its chain of thought in a highly data-efficient training process"; the constraints on scaling this approach, the announcement says, differ substantially from those of LLM pretraining ([[Learning to reason with LLMs]]). No algorithm of the catalogue is named.