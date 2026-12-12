---
type: definition
kind: object
family: trained-model
summary: "OpenAI's closed model of November 2023, the next generation of GPT-4: more capable, with knowledge of world events up to April 2023, a 128k context window and prices below GPT-4's."
axis: architecture
source: "[[OpenAI 2023 DevDay announcement]]"
locator: "Section \"GPT‑4 Turbo with 128K context\""
# Release
developer: OpenAI
released: "2023-11-06"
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
context-length: 128000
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

**GPT-4 Turbo** is OpenAI's closed model of 6 November 2023, launched as a preview of the next generation of [[GPT-4]] and made available to paying developers under the name `gpt-4-1106-preview` ([[OpenAI 2023 DevDay announcement]]). OpenAI says it is more capable than GPT-4 and has knowledge of world events up to April 2023, that it has a 128k context window — enough for the equivalent of more than 300 pages of text in a single prompt — and that its input tokens are 3x and its output tokens 2x cheaper than GPT-4's ([[OpenAI 2023 DevDay announcement]]). It can also accept images as inputs in the Chat Completions API, under the name `gpt-4-vision-preview`, with vision support planned for the main model as part of its stable release ([[OpenAI 2023 DevDay announcement]]). The announcement is a product announcement: it states no parameter count, no architecture, no layer, width or head counts, no vocabulary size, no number of pretraining tokens, no optimizer, schedule, batch size or number format, and no pretraining or post-training procedure; those properties are left empty ([[OpenAI 2023 DevDay announcement]]).

```quote
We released the first version of GPT‑4 in March and made GPT‑4 generally available to all developers in July. Today we’re launching a preview of the next generation of this model, GPT‑4 Turbo. [...] GPT‑4 Turbo is more capable and has knowledge of world events up to April 2023. It has a 128k context window so it can fit the equivalent of more than 300 pages of text in a single prompt. We also optimized its performance so we are able to offer GPT‑4 Turbo at a 3x cheaper price for input tokens and a 2x cheaper price for output tokens compared to GPT‑4.
```

## Remarks

- The announcement is a product announcement and not a technical report: it states no parameter count, no architecture, no layer, width or head counts, no vocabulary size, no number of pretraining tokens, no optimizer, learning-rate schedule, batch size or number format, and no pretraining or post-training procedure. Those properties are left empty rather than filled from anything the announcement does not state. It publishes no weights, so `open-weights` is `no` and `license` and `config` are left empty.
- `released` is the date of the announcement, 6 November 2023, when the preview became available to paying developers; the announcement says the stable production-ready model was planned for the coming weeks.
- `context-length` is 128000: the announcement says the model has a 128k context window, which the property records as 128000 tokens.
- `modalities` records text and image: the announcement says GPT-4 Turbo can accept images as inputs in the Chat Completions API, under the name `gpt-4-vision-preview`, with vision support planned for the main model as part of its stable release.
- The announcement says nothing about a reasoning mode or about distillation, so `reasoning-mode` and `distilled-from` are left empty. It names no post-training method, so `post-training` is left empty; the report of [[GPT-4]] says GPT-4 was fine-tuned with reinforcement learning from human feedback ([[openai2023gpt4]]), but that report says nothing about GPT-4 Turbo.
- The announcement does not say how GPT-4 Turbo was pretrained or whether it predicts more than the next token, so `multi-token-prediction` is left empty; the report of [[GPT-4]] says GPT-4 was pretrained to predict the next token, but that report says nothing about GPT-4 Turbo.
- The `token-mixer` is left empty: the announcement does not name the attention mechanism of its layers, and the report of [[GPT-4]] says only that GPT-4 is a Transformer-style model.
