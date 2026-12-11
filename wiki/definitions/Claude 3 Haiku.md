---
type: definition
kind: object
family: trained-model
summary: "Anthropic's smallest and fastest Claude 3 model, released 13 March 2024, with a 200,000-token context window and vision."
axis: architecture
source: "[[Claude 3 Haiku announcement]]"
locator: "Opening paragraph"
# Release
developer: Anthropic
released: "2024-03-13"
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
context-length: 200000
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
data: "A proprietary mix of publicly available information on the internet as of August 2023, non-public data from third parties, data provided by data-labeling services and paid contractors, and data generated internally; no user prompt or output data was used."
# Post-training
post-training: "[[Reinforcement learning from human feedback]]"
reasoning-mode:
distilled-from:
review: draft
---

**Claude 3 Haiku** is the smallest and fastest model of the Claude 3 family that Anthropic announced on 4 March 2024, released on 13 March 2024 alongside Claude 3 Sonnet and Claude 3 Opus ([[Introducing the next generation of Claude]], [[Claude 3 Haiku announcement]]). Anthropic calls it its fastest, most compact model for near-instant responsiveness, which answers simple queries and requests with unmatched speed ([[Introducing the next generation of Claude]]); the announcement of its release says it is three times faster than its peers for the vast majority of workloads, processing 21K tokens per second for prompts under 32K tokens ([[Claude 3 Haiku announcement]]). It takes text and images and returns text: the Claude 3 models are a family of large multimodal models in which all new models have vision capabilities that enable them to process and analyze image data ([[Claude 3 Model Card]]). It has a context window of 200,000 tokens; the announcement says the family initially offers a 200K context window upon launch, while all three models are capable of accepting inputs exceeding 1 million tokens ([[Introducing the next generation of Claude]]). Its pretraining data is a proprietary mix of publicly available information on the internet as of August 2023, non-public third-party data, data from data-labeling services and paid contractors, and internally generated data, and no user prompt or output data was used ([[Claude 3 Model Card]]). Its training techniques include pre-training on large diverse data through methods like word prediction and human feedback techniques that elicit helpful, harmless, honest responses, with Constitutional AI, which the card says was used to align Claude with human values during reinforcement learning by rules and principles based on sources such as the UN Declaration of Human Rights ([[Claude 3 Model Card]]). Anthropic reports that it performs as well as or better than Claude 2 on most pure-text tasks, while Sonnet and Opus significantly outperform it, and classifies all Claude 3 models at AI Safety Level 2 (ASL-2) ([[Claude 3 Model Card]]).

```quote
Today we’re releasing Claude 3 Haiku, the fastest and most affordable model in its intelligence class. With state-of-the-art vision capabilities and strong performance on industry benchmarks, Haiku is a versatile solution for a wide range of enterprise applications. The model is now available alongside Sonnet and Opus in the Claude API and on claude.ai for our Claude Pro subscribers.
```

## Remarks

- The model card and the two announcements state no parameter count, no layer, width or head counts, no vocabulary size, no number of pretraining tokens, no optimizer, no learning-rate schedule, no batch size and no precision, and the model has no published configuration file, so those properties are left empty; the properties of the catalogue that a developer has not disclosed are left out.
- The announcement and the model card do not publish the weights or a licence, so `open-weights` is `no` and `license` is left empty. The family was announced on 4 March 2024 and the model itself was released on 13 March 2024, the date of its announcement page, so `released` is the day.
- The announcement says the Claude 3 models have sophisticated vision capabilities and the model card says all new models have vision capabilities, so the model is recorded as taking text and image inputs. The announcement gives the context window as 200K, with 1M tokens available for specific use cases, so `context-length` is 200000.
- The model card says the models employ training methods such as unsupervised learning and Constitutional AI, that training includes pre-training on large diverse data through methods like word prediction and human feedback techniques that elicit helpful, harmless, honest responses, and that Constitutional AI aligns Claude with human values during reinforcement learning (Sections 1 and 2.6). The card does not name a post-training method for these models by a name the wiki has an entry for; `post-training` names reinforcement learning from human feedback for the human feedback techniques the card describes, and the card's one mention of "RLHF" ("alongside our RLHF and red-teaming research", Section 2.6) is Anthropic's published research, not a method it states was used on this model.
- The model card says nothing about a reasoning mode, so `reasoning-mode` is left empty. The card reports that Claude 3 Haiku achieves 95.9% average recall on the Needle In A Haystack evaluation at all context lengths and 91.9% at 200k context length (Section 5.8.2, Table 7).
