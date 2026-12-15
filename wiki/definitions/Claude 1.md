---
type: definition
kind: object
family: trained-model
summary: "Anthropic's next-generation AI assistant of March 2023, the high-performance version offered with the lighter Claude Instant, accessible through a chat interface and an API."
axis: architecture
source: "[[Claude announcement]]"
locator: "the announcement of 14 March 2023"
# Release
developer: Anthropic
released: "2023-03-14"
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
review: draft
---

**Claude 1** is Anthropic's next-generation AI assistant, offered from 14 March 2023 through a chat interface and an API in the developer console, and capable of a wide variety of conversational and text processing tasks, including summarization, search, creative and collaborative writing, Q&A and coding ([[Claude announcement]]). The announcement offers it as the high-performance version of two released that day, Claude and Claude Instant: Claude is a state-of-the-art high-performance model, and Claude Instant a lighter, less expensive, and much faster option ([[Claude announcement]]). The announcement presents it as based on Anthropic's research into training helpful, honest, and harmless AI systems, and reports that early customers found it much less likely to produce harmful outputs, easier to converse with, and more steerable, and able to take direction on personality, tone, and behavior ([[Claude announcement]]). Its weights were not released and no licence was published with them, so `open-weights` is `no` and `license` is left empty; the announcement states no architecture, size, context length, pretraining or post-training detail, so those properties are left empty.

```quote
Claude is a next-generation AI assistant based on Anthropic’s research into training helpful, honest, and harmless AI systems. Accessible through chat interface and API in our developer console, Claude is capable of a wide variety of conversational and text processing tasks while maintaining a high degree of reliability and predictability. [...] We’re offering two versions of Claude today: Claude and Claude Instant. Claude is a state-of-the-art high-performance model, while Claude Instant is a lighter, less expensive, and much faster option.
```

## Remarks

- The announcement of 14 March 2023 does not name the model "Claude 1": it offers it under the name "Claude", next to the lighter "Claude Instant". The wiki names the entry "Claude 1" because later Anthropic announcements name the earlier models by that name, with minor versions: the announcement of Claude 2 of 11 July 2023 reports its results against "Claude 1.3" ([[Claude 2 announcement]]). The lighter version released the same day has its own entry, [[Claude Instant]].
- Anthropic published no technical report, model card or configuration file for this model. The announcement states no parameter count, architecture, layer or head counts, vocabulary size, context length, number of pretraining tokens, optimizer, schedule, batch size, precision, training data or post-training method, and it publishes no configuration file, so every property below the release group is left empty; the July 2023 model card for Claude 2 says the earlier Claude models use a transformer architecture and are trained via unsupervised learning, RLHF and Constitutional AI, but it names no property of this model, so nothing is filled from it ([[Claude 2 Model Card]]).
- The announcement does not publish the weights or a licence, so `open-weights` is `no` and `license` is left empty. The page carries the publication date 14 March 2023, so `released` is that day.
- No source names a modality for this model: the announcement describes conversational and text processing tasks and a wide variety of use cases, all of them text, so `modalities` is `[text]`. It says nothing about a reasoning mode, so `reasoning-mode` is left empty.
