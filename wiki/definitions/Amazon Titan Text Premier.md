---
type: definition
kind: object
family: trained-model
summary: "Amazon's closed text-generation LLM of May 2024, the most capable of the Amazon Titan Text family, with a 32K-token context and post-training by supervised fine-tuning and RLHF."
axis: architecture
source: "[[Titan Text Premier service card]]"
locator: "Overview; Intended use cases and limitations; Design of Amazon Titan Text Premier"
# Release
developer: Amazon
released: "2024-05-07"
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
context-length: 32000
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
data: "Curated data from a variety of sources, including licensed and proprietary data, open source datasets, and publicly available data where appropriate."
# Post-training
post-training: "[[Reinforcement learning from human feedback]]"
reasoning-mode:
distilled-from:
review: draft
---

**Amazon Titan Text Premier** is a proprietary text-generation large language model of Amazon, the latest and most capable model of the [[Amazon Titan Text Lite]] and [[Amazon Titan Text Express]] family, which became available in Amazon Bedrock on 7 May 2024 ([[Titan Text Premier launch post]]) and is offered through Amazon Bedrock alone, the service card calling the family proprietary ([[Titan Text Premier service card]]). The card, which applies to the release current as of 7 May 2024, says the model performs token inference with transformer-based generative machine learning: given a prompt it predicts the next most likely token, appends it and iterates until a stopping condition is met. Its context length is up to 32K tokens and it is optimized for English, though it is trained on multilingual text; it serves text generation, dialog, in-context learning, retrieval augmented generation, orchestration and customization. Its weights were adjusted by supervised fine-tuning and [[Reinforcement learning from human feedback|RLHF]] on top of pre-training on curated data from licensed and proprietary data, open-source datasets and publicly available data where appropriate, and it can be fine-tuned further on a customer's own labeled data, and a customized model is only available to the customer that customized it.

```quote
Amazon Titan Text is a family of proprietary large language models (LLMs) designed for enterprise use cases. [...] Following Titan Text Lite and Titan Text Express, Titan Text Premier is the latest LLM in the Amazon Titan family. [...] Titan Text LLMs perform token inference using transformer-based generative machine learning. [...] we adjust model weights via supervised fine tuning (SFT) and reinforcement learning with human feedback (RLHF) to increase the alignment between Titan Text LLMs and our design goals
```

## Remarks

- The service card is a product and responsibility document and not a technical report: it states no parameter count, no number of layers, widths, heads, vocabulary size or experts, no number of pre-training tokens, no optimizer, learning-rate schedule, batch size or number format, and no configuration file. Those properties are left empty rather than filled from anything the card does not state.
- The model is closed: the service card calls Amazon Titan Text a family of proprietary large language models, so `open-weights` is `no` and no licence is published, and `license` and `config` are left empty. The card never says the weights are not published; the property records the inference from "proprietary" and from the model being a managed subservice of Amazon Bedrock used through the Console and the Bedrock API.
- `released` is 7 May 2024: the service card applies to the release of Titan Text Premier current as of that date, and the launch announcement of its availability in Amazon Bedrock carries the same date.
- `context-length` is 32000: the card says the context length is up to 32K tokens.
- `data` is what the card says of the pre-training data: curated data from licensed and proprietary sources, open-source datasets and publicly available data where appropriate. The card defines no cutoff date for the training data.
- The card names supervised fine-tuning and RLHF but no RL algorithm under RLHF, so `post-training` names only [[Reinforcement learning from human feedback]]; supervised fine-tuning names no catalogue entry of its own and so is not a property value.
- The card says nothing about distillation, so `distilled-from` is left empty, and about any reasoning mode, so `reasoning-mode` is left empty.
- The entry keeps the `architecture` axis the family gives a trained model, but the card names no token mixer entry, positional encoding, activation, normalization or connection scheme beyond "transformer-based", and every such property is left empty.
