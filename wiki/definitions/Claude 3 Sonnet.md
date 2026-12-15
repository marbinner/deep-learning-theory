---
type: definition
kind: object
family: trained-model
summary: "Anthropic's middle model of the Claude 3 family of March 2024, which balances intelligence against speed and cost; its weights were not released."
axis: architecture
source: "[[Introducing the next generation of Claude]]"
locator: "Section \"Model details\""
# Release
developer: Anthropic
released: "2024-03-04"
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

**Claude 3 Sonnet** is the middle model of the Claude 3 family of large multimodal models that Anthropic announced on 4 March 2024, between Claude 3 Haiku and Claude 3 Opus ([[Introducing the next generation of Claude]], [[Claude 3 Opus]], [[Claude 3 Haiku]]). Anthropic says it strikes the ideal balance between intelligence and speed, particularly for enterprise workloads: it delivers strong performance at a lower cost than its peers, is engineered for high endurance in large-scale AI deployments, and is for the vast majority of workloads 2x faster than Claude 2 and Claude 2.1 with higher levels of intelligence ([[Introducing the next generation of Claude]]). It takes text and images and returns text: the Claude 3 models are a family of large multimodal models in which all new models have vision capabilities that enable them to process and analyze image data ([[Claude 3 Model Card]]). It has a context window of 200,000 tokens; the announcement says the family will initially offer a 200K context window upon launch while all three models are capable of accepting inputs exceeding 1 million tokens ([[Introducing the next generation of Claude]]), and the model card reports that the Claude 3 models support contexts reaching at least 1M tokens while 200k-token contexts are offered in production ([[Claude 3 Model Card]]). Its pretraining data is a proprietary mix of publicly available information on the internet as of August 2023, non-public third-party data, data from data-labeling services and paid contractors, and internally generated data, and no user prompt or output data was used ([[Claude 3 Model Card]]). Its training techniques include pre-training on large diverse data through methods like word prediction and human feedback techniques that elicit helpful, harmless, honest responses, with Constitutional AI, which the card says aligns Claude with human values during reinforcement learning by rules and principles based on sources such as the UN Declaration of Human Rights ([[Claude 3 Model Card]]). Anthropic classifies the Claude 3 models at AI Safety Level 2 (ASL-2) ([[Introducing the next generation of Claude]]).

```quote
Claude 3 Sonnet strikes the ideal balance between intelligence and speed—particularly for enterprise workloads. It delivers strong performance at a lower cost compared to its peers, and is engineered for high endurance in large-scale AI deployments.
```

## Remarks

- The model card and the announcement state no parameter count, no layer, width or head counts, no vocabulary size, no number of pretraining tokens, no optimizer, no learning-rate schedule, no batch size and no precision, and the model has no published configuration file, so those properties are left empty; the properties of the catalogue that a developer has not disclosed are left out.
- The announcement and the model card do not publish the weights or a licence, so `open-weights` is `no` and `license` is left empty. The family was announced on 4 March 2024, the date of the announcement page, so `released` is the day.
- The announcement says the Claude 3 models have sophisticated vision capabilities and the model card says all new models have vision capabilities, so the model is recorded as taking text and image inputs. The announcement gives the context window as 200K, with 1M tokens available for specific use cases, so `context-length` is 200000.
- The model card says the models employ training methods such as unsupervised learning and Constitutional AI, that training includes pre-training on large diverse data through methods like word prediction and human feedback techniques that elicit helpful, harmless, honest responses, and that Constitutional AI aligns Claude with human values during reinforcement learning (Sections 1 and 2.6). The card does not name a post-training method for these models by a name the wiki has an entry for; `post-training` names reinforcement learning from human feedback for the human feedback techniques the card describes, and the card's one mention of "RLHF" ("alongside our RLHF and red-teaming research", Section 2.6) is Anthropic's published research, not a method it states was used on this model.
- The model card says nothing about a reasoning mode, so `reasoning-mode` is left empty. The card reports that Claude 3 Sonnet achieves 95.4% average recall on the Needle In A Haystack evaluation at all context lengths and 91.4% at 200k context length (Section 5.8.2, Table 7).
