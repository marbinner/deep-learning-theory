---
type: definition
kind: object
family: trained-model
summary: "Amazon's all-in-one multimodal model of December 2025, which takes text, images, video and speech and generates text and images, with a 1M-token context window; closed, in preview."
axis: architecture
source: "[[Nova 2 Omni announcement]]"
locator: "Announcement, paragraphs 1 and 3"
# Release
developer: Amazon
released: "2025-12-02"
open-weights: no
license:
modalities: [text, image, video, audio]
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
context-length: 1000000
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

**Amazon Nova 2 Omni** is Amazon's all-in-one model for multimodal reasoning and image generation, announced in preview on 2 December 2025, which takes text, images, video and speech as inputs and generates both text and image outputs ([[Nova 2 Omni announcement]]). The announcement calls it the industry's first reasoning model with these input and output types, and says it enables multimodal understanding, image generation and editing with natural language, and speech transcription. It supports a 1M-token context window, 200+ languages for text processing and 10 languages for speech input, transcribes, translates and summarizes multi-speaker conversations with native reasoning, and offers flexible reasoning controls for depth and budget. It is in preview with early access for Nova Forge customers, and Amazon has not released its weights.

```quote
We are excited to announce Amazon Nova 2 Omni, an all-in-one model for multimodal reasoning and image generation. It is the industry’s first reasoning model that supports text, images, video, and speech inputs while generating both text and image outputs. It enables multimodal understanding, image generation and editing using natural language, and speech transcription. [...] The model supports a 1M token context window, 200+ languages for text processing and 10 languages for speech input.
```

## Remarks

- The announcement is a product announcement and not a technical report: it states no parameter count, no architecture, no layer, width or head counts, no vocabulary size, no number of pretraining tokens, no optimizer, learning-rate schedule, batch size or number format, and no description of the training or post-training data or methods. Those properties are left empty rather than filled from anything the announcement does not state. It publishes no weights, so `open-weights` is `no` and `license` and `config` are left empty. The announcement names no model whose outputs trained Nova 2 Omni, so `distilled-from` is left empty.
- `released` is the date of the announcement, 2 December 2025, when the model became available in preview to Nova Forge customers through an AWS account team; the announcement gives no other date.
- `modalities` records what the model takes, as the announcement describes it: text, images, video and speech. It also generates text and image outputs.
- `context-length` is 1000000: the announcement says the model supports a 1M-token context window, which the property records as 1000000 tokens.
- `reasoning-mode` is left empty: the announcement calls the model a reasoning model and says it has flexible reasoning controls for depth and budget and native reasoning for speech, but it does not say whether the model can be set not to reason, so the catalogue's `switchable` is not stated by the source. The announcement also gives no name to any post-training method, so `post-training` is left empty.
- The entry keeps the `architecture` axis that the family gives a trained model, but the announcement does not disclose the architecture itself, and every architectural property is left empty.