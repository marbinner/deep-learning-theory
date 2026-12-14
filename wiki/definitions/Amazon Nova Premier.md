---
type: definition
kind: object
family: trained-model
summary: "Amazon's most capable multimodal model and teacher for model distillation, announced 30 April 2025: it takes text, images and videos and generates text, over a 1,000,000-token context; closed, its weights were not released."
axis: architecture
source: "[[Nova Premier technical report]]"
locator: "Abstract; Section 1"
# Release
developer: Amazon
released: "2025-04-30"
open-weights: no
license:
modalities: [text, image, video]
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

**Amazon Nova Premier** is the most capable multimodal model of the Amazon Nova family and its teacher for model distillation, of which Amazon published the technical report and model card on 30 April 2025 as an addendum to the family report ([[Nova Premier technical report]]); the AWS What's New post of the same date announces its general availability through Amazon Bedrock. It is a multimodal understanding model: it processes text, images and videos, and generates text, with a context length of one million tokens, which the report says enables the analysis of large codebases, documents longer than 400 pages or 90-minute-long videos in a single prompt (Abstract; Section 1). What is particular about it, as the report states, is its role as a teacher: customers can use Amazon Bedrock to create customized variants of Nova Pro, Nova Lite and Nova Micro that, as the report says, maintain high accuracy while offering improved speed and cost efficiency (Abstract), and the report says Nova Premier has been optimized for code generation, retrieval-augmented generation, video understanding, document understanding, function calling and agentic interactions (Section 1). The report gives no numbers of the architecture and no description of its pretraining or post-training, and Amazon has not released its weights.

```quote
We present Amazon Nova Premier, our most capable multimodal foundation model and teacher for model distillation. Nova Premier processes text, images, and videos with a one-million token context window enabling analysis of large codebases, long documents, and long videos in a single prompt. [...] In this document, we introduce Nova Premier, our most capable multimodal understanding model for complex tasks and teacher for model distillation. Nova Premier has a context length of one million tokens, which enables the analysis of large codebases, documents longer than 400 pages, or 90-minute-long videos.
```

## Remarks

- The report is the source of this entry and states no property of Nova Premier beyond what the entry fills in. It gives no parameter count, no layer, width, head or vocabulary numbers, no token counts, no optimizer, no schedule, no batch size and no precision, so those properties are left empty; a property of the catalogue that a developer has not disclosed is left out.
- The weights were not released: the report publishes no weights or licence, the AWS What's New post of 30 April 2025 announces the general availability of the model through Amazon Bedrock, and the AWS user guide gives no licence, so `open-weights` is `no` and `license` and `config` are left empty.
- The report says it was published on 30 April 2025 as an addendum to the family report, and the AWS What's New post of the same date says it announces the general availability of Nova Premier and that the model is available in Amazon Bedrock, so `released` is `2025-04-30`.
- The report says Nova Premier processes text, images and videos (Abstract) and the AWS user guide lists its input modalities as text, image and video, so `modalities` carries text, image and video; the same user guide lists its output modality as text, which the report itself does not state. The report gives the context length as one million tokens (Abstract; Section 1), so `context-length` is 1000000.
- The report describes what Nova Premier is used for as a teacher for model distillation, a phrase without a method: customers use Amazon Bedrock to create customized variants of Nova Pro, Nova Lite and Nova Micro, as the report words it (the AWS What's New post names the product Amazon Bedrock Model Distillation, and the entry follows the report). It names no model whose outputs trained Nova Premier itself and no post-training method Nova Premier went through, so `post-training`, `reasoning-mode` and `distilled-from` are left empty. The report says its responsible-AI requirements were infused through data collection, pre-training, post-training and deployment, but names no method of either.
- The entry keeps the `architecture` axis that the family gives a trained model, but the report does not disclose the architecture itself, and every architectural property is left empty; the family report on which it builds says only that its multimodal models Nova Pro and Lite "take text, images, documents, and video as input and generate text as output", and says nothing about Nova Premier's own architecture.
- The report's benchmark and runtime tables are measurements of the hosted model and are not properties of the architecture; the entry names none of them.
- The quote was copied from the report's PDF as its page shows it; the report is not on arXiv, so `dlt verify` cannot compare it with a paper.
