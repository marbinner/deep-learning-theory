---
type: definition
kind: object
family: trained-model
summary: "Amazon's closed text model of November 2023, with an 8,000-token context, trained on curated data and post-trained with SFT and RLHF."
axis: architecture
source: "[[Titan Text Service Card]]"
locator: "Overview; Intended use cases and limitations; Design, Controllability"
# Release
developer: Amazon
released: "2023-11-29"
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
context-length: 8000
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

**Amazon Titan Text Express** is one of the two language models of Amazon Titan Text, the family of proprietary large language models that the AWS AI Service Card of 29 November 2023 describes as designed for enterprise use cases, each generating a text completion in response to a text prompt ([[Titan Text Service Card]], Overview). It has a context length of up to 8,000 tokens, which the card says makes it well-suited to a wide range of advanced, general language tasks such as open-ended text generation and conversational chat, as well as support for retrieval augmented generation; at launch it is optimized for English, with multilingual support for more than 100 additional languages available in preview, although its safety guardrails for this release are intended for use in English only ([[Titan Text Service Card]], Intended use cases and limitations; Languages). The card says Amazon pre-trained the model on curated data from a variety of sources, including licensed and proprietary data, open source datasets, and publicly available data where appropriate, and adjusted its weights via supervised fine tuning and reinforcement learning with human feedback to increase the alignment between Titan Text LLMs and its design goals, with safety filters tuned to block or evade potentially harmful prompts and responses ([[Titan Text Service Card]], Design, Controllability).

```quote
Amazon Titan Text Express has a context length of up to 8,000 tokens, making it well-suited for a wide range of advanced, general language tasks such as open-ended text generation and conversational chat, as well as support for RAG. [...] 1/ we pre-train the LLM using curated data from a variety of sources, including licensed and proprietary data, open source datasets, and publicly available data where appropriate; 2/ we adjust model weights via supervised fine tuning (SFT) and reinforcement learning with human feedback (RLHF) to increase the alignment between Titan Text LLMs and our design goals
```

## Remarks

- The model is closed: the service card calls Amazon Titan Text a family of proprietary large language models, so `open-weights` is `no` and no licence is published, and `license` is left empty. The card applies to the release of Titan Text Lite and Titan Text Express current as of 29 November 2023, and the announcement of their general availability carries the same date, so `released` is "2023-11-29". The model is a text model: each LLM generates a text completion in response to a text prompt, so `modalities` is `[text]`. The model has no published configuration file, so `config` is left empty.
- `context-length` is 8,000: the card gives the context length of Titan Text Express as up to 8,000 tokens. The launch announcement says a maximum context length of 8,192 tokens, and the Bedrock documentation says 8K; the card is the source this entry cites, so its number is the one recorded.
- The card gives no parameter count, no number of layers, width, feed-forward width, head counts, vocabulary size or number of pretraining tokens, no optimizer, schedule, batch size or precision, and no statement about tied embeddings, so those properties are left empty and empty means the source does not state it. The card says the models are "transformer-based" but names no token mixer, positional encoding, normalization, connection or activation, and no property of a family entry is filled from a source that does not name it.
- `data` records what the card says of the pretraining data: curated data from a variety of sources, including licensed and proprietary data, open source datasets, and publicly available data where appropriate. The card gives no token count for it.
- `post-training` names [[Reinforcement learning from human feedback]]: the card says the model weights are adjusted via supervised fine tuning (SFT) and reinforcement learning with human feedback (RLHF). The catalogue has no entry for supervised fine tuning, so that stage is described here and not linked. The card names no reasoning mode and distils the model from no other model, so `reasoning-mode` and `distilled-from` are left empty.