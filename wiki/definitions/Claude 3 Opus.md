---
type: definition
kind: object
family: trained-model
summary: "Anthropic's largest model of the Claude 3 family of March 2024."
axis: architecture
source: "[[Introducing the next generation of Claude]]"
locator: "Model details"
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

**Claude 3 Opus** is the largest and most capable model of the Claude 3 family that Anthropic announced on 4 March 2024, a family of large multimodal models that also includes Claude 3 Sonnet and Claude 3 Haiku ([[Introducing the next generation of Claude]]). It takes text and images and returns text, with a context window of 200,000 tokens; the announcement says the family will initially offer a 200K context window and that the models are capable of accepting inputs exceeding 1 million tokens ([[Claude 3 Model Card]]). Anthropic calls it its most intelligent model, with best-in-market performance on highly complex tasks ([[Introducing the next generation of Claude]]), and the model card reports that it achieved a 99.4% average recall on the Needle in a Haystack evaluation, 98.3% at 200k context length, and that all Claude 3 models are classified as AI Safety Level 2 ([[Claude 3 Model Card]]). Its pretraining data is a proprietary mix of publicly available information on the internet as of August 2023, non-public third-party data, data from data-labeling services and paid contractors, and internally generated data, and no user prompt or output data was used ([[Claude 3 Model Card]]). Its training techniques include pre-training on large diverse data and human feedback techniques that elicit helpful, harmless and honest responses, with rules and principles drawn from sources such as the UN Declaration of Human Rights ([[Claude 3 Model Card]]).

```quote
Claude 3 Opus is our most intelligent model, with best-in-market performance on highly complex tasks. It can navigate open-ended prompts and sight-unseen scenarios with remarkable fluency and human-like understanding.
```

## Remarks

- The model card and the announcement state no parameter count, architecture, layer or head counts, vocabulary size, number of pretraining tokens, optimizer, schedule, batch size or precision, and the model has no published configuration file, so those properties are left empty. The properties of the catalogue that a developer has not disclosed are left out.
- The card is a safety and evaluation report, not a technical report. It says the models were trained on a proprietary mix of publicly available information on the internet as of August 2023, non-public third-party data, data from data-labeling services and paid contractors, and internally generated data, and that no user prompt or output data was used (Section 2.5). It says the training techniques include pre-training on large diverse data and human feedback techniques, with rules and principles such as those of the UN Declaration of Human Rights (Section 2.6), so `post-training` names reinforcement learning from human feedback, the entry the wiki has; the card names no other method the wiki has an entry for.
- The announcement and the model card do not publish the weights or a licence, so `open-weights` is `no` and `license` is left empty. The model card says the family was announced in March 2024, and the announcement page carries the date 4 March 2024, so `released` is the day.
- The announcement says the Claude 3 models have sophisticated vision capabilities and the model card says all new models have vision capabilities, so the model is recorded as taking text and image inputs. The announcement gives the context window as 200K, with 1M tokens available for specific use cases, so `context-length` is 200000.
- The card says nothing about a reasoning mode, so `reasoning-mode` is left empty.
