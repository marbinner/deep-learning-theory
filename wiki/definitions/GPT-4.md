---
type: definition
kind: object
family: trained-model
summary: "OpenAI's closed multimodal Transformer language model of March 2023, pretrained to predict the next token on publicly available and licensed data and fine-tuned with RLHF, whose architecture and size are undisclosed."
axis: architecture
source: "[[openai2023gpt4]]"
locator: "Section 2"
# Release
developer: OpenAI
released: "2023-03"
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
multi-token-prediction: no
data: "Publicly available data (such as internet data) and data licensed from third-party providers."
# Post-training
post-training: "[[Reinforcement learning from human feedback]]"
reasoning-mode:
distilled-from:
review: draft
---

**GPT-4** is OpenAI's closed multimodal [[Transformers|Transformer]]-style language model, released in March 2023, which takes image and text inputs and returns text. It is pretrained to predict the next token on publicly available data and data licensed from third parties, then fine-tuned with [[Reinforcement learning from human feedback|reinforcement learning from human feedback]] ([[openai2023gpt4]]). OpenAI states that the report contains no further details about the architecture, including model size, hardware, training compute, dataset construction or training method, so those properties are left empty ([[openai2023gpt4]]).

```quote
This report focuses on the capabilities, limitations, and safety properties of GPT-4. GPT-4 is a Transformer-style model [39] pre-trained to predict the next token in a document, using both publicly available data (such as internet data) and data licensed from third-party providers. The model was then fine-tuned using Reinforcement Learning from Human Feedback (RLHF) [40]. Given both the competitive landscape and the safety implications of large-scale models like GPT-4, this report contains no further details about the architecture (including model size), hardware, training compute, dataset construction, training method, or similar.
```

## Remarks

- The technical report states only that GPT-4 is a Transformer-style model and discloses no architecture beyond that; it gives no parameter count, layer, width or head counts, vocabulary, context length, number of pretraining tokens, optimizer, schedule, batch size, precision or training data construction. Those properties are left empty rather than guessed. The `token-mixer` is left empty for the same reason: the report does not name the attention mechanism of its layers.
- `released` is the month of the report's first version, 2023-03-15, which the report describes as accompanying the release. The report gives no separate release date.
- The report says that GPT-4 was pretrained to predict the next token, so `multi-token-prediction` is `no`.
- `open-weights` is `no`: the report publishes no weights and no configuration file, and the model is described as a deployed model rather than a downloadable one.
