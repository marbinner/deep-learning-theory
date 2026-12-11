---
type: definition
kind: object
family: trained-model
summary: "OpenAI's unified system of August 2025: a fast model for most questions, a deeper reasoning model for harder ones, and a router between them."
axis: architecture
source: "[[singh2025openai]]"
locator: "Section 1"
# Release
developer: OpenAI
released: "2025-08"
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
reasoning-mode: switchable
distilled-from:
review: draft
---

**GPT-5** is a unified system of language models that OpenAI released in August 2025: a fast model, `gpt-5-main`, that answers most questions; a deeper reasoning model, `gpt-5-thinking`, for harder problems; and a real-time router that chooses between them from the conversation type, its complexity, the tools it needs and explicit intent, such as a request to think hard ([[singh2025openai]]). The card says that the models were trained on diverse datasets, including information publicly available on the internet, information accessed through third parties, and information that users, human trainers and researchers provide or generate, and that the reasoning models are trained to reason through reinforcement learning and to produce a long internal chain of thought before they answer; all of the models use safe-completions, a safety training that centres on the safety of the assistant's output rather than on a binary classification of the user's intent. Once usage limits are reached, a mini version of each model handles the remaining queries, and the card says that OpenAI plans to integrate the capabilities into a single model.

```quote
GPT-5 is a unified system with a smart and fast model that answers most questions, a deeper reasoning model for harder problems, and a real-time router that quickly decides which model to use based on conversation type, complexity, tool needs, and explicit intent (for example, if you say “think hard about this” in the prompt). The router is continuously trained on real signals, including when users switch models, preference rates for responses, and measured correctness, improving over time. Once usage limits are reached, a mini version of each model handles remaining queries. In the near future, we plan to integrate these capabilities into a single model.
```

## Remarks

- The card is a safety evaluation and not a technical report: it states no parameter count, no number of layers, width, attention heads, feed-forward configuration or vocabulary, no context length, no number of pretraining tokens, and no optimizer, learning-rate schedule, batch size or number format, and it publishes no weights, no licence for them and no configuration file. Those properties are left empty rather than filled from anything the card does not state.
- The name covers several models, `gpt-5-main`, `gpt-5-main-mini`, `gpt-5-thinking`, `gpt-5-thinking-mini`, `gpt-5-thinking-nano` and `gpt-5-thinking-pro`, of which the last is `gpt-5-thinking` with parallel test-time compute (Section 1). The entry is for the system as the card defines it, and no one network is described.
- The card names reinforcement learning as the training method of the reasoning models and safe-completions as the approach to safety training. Of post-training it says that the models were post-trained to reduce sycophancy, with a score of responses to conversations representative of production data used as a reward signal (Section 3.3), and it names no algorithm of the catalogue, so `post-training` is left empty.
- The card is dated 13 August 2025 and gives no day of release, so `released` is the month. It evaluates image input (Section 3.9), which is why `modalities` includes images.
