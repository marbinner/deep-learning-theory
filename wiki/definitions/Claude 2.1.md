---
type: definition
kind: object
family: trained-model
summary: "Anthropic's closed language model of November 2023, an update of Claude 2.0 that offered the full 200K-token context window, cut false statements in half and added beta tool use and system prompts."
axis: architecture
source: "[[Claude 2.1 announcement]]"
locator: "200K Context Window; 2x Decrease in Hallucination Rates"
variant-of: "[[Claude 2]]"
# Release
developer: Anthropic
released: "2023-11-21"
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
data:
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Claude 2.1** is a general-purpose large language model from Anthropic, announced on 21 November 2023 over the API and on the claude.ai chat experience, which the model card appendix describes as a new release that builds additional product features and functionality on top of Claude 2.0 rather than a new base model, similar to Claude 2.0 in most other respects ([[Claude 2.1 announcement]], [[Claude 2.1 model card]]). What the announcement says is particular to it is that it offers the full 200K-token context window that Claude 2.0 was trained with but its launch supported only at 100K — 200,000 tokens, roughly 150,000 words or over 500 pages of material, which Anthropic calls an industry first — that it made a 2x decrease in false statements compared to Claude 2.0 on a curated set of complex factual questions, and that it added two product features to the API: beta tool use, which lets the model orchestrate across developer-defined functions or APIs, search over web sources and retrieve information from private knowledge bases, and system prompts, which let users provide custom instructions ([[Claude 2.1 announcement]], [[Claude 2.1 model card]]). The model card appendix also reports, on its own evaluations of faithfulness to long documents, a 30% reduction in incorrect answers and a 3-4x lower rate of mistakenly concluding a document supports a particular claim ([[Claude 2.1 model card]]).

```quote
Our latest model, Claude 2.1, is now available over API in our Console and is powering our claude.ai chat experience. Claude 2.1 delivers advancements in key capabilities for enterprises—including an industry-leading 200K token context window, significant reductions in rates of model hallucination, system prompts and our new beta feature: tool use.
```

## Remarks

- The announcement and the model card appendix state no parameter count, architecture, layer or head counts, vocabulary size, number of pretraining tokens, optimizer, schedule, batch size or precision, and the model has no published configuration file, so those properties are left empty. The appendix says Claude 2.1 is not a new base model and remains similar to Claude 2.0 in most other respects, but neither source names the transformer components of Claude 2.0 either, so `token-mixer`, `activation`, `normalization`, `connection` and the other architectural properties are left empty.
- The announcement and the model card appendix do not publish the weights or a licence, so `open-weights` is `no` and `license` is left empty. The announcement page carries the publication date 21 November 2023, and the appendix was added to the model card the same day, so `released` is the day.
- Claude 2.0 was trained with a context window of 200K tokens while its launch supported 100K; with Claude 2.1 support was increased to the full 200K, so `context-length` is 200000, the context the model offers ([[Claude 2.1 model card]], [[Claude 2.1 announcement]]).
- Neither source names a modality. The appendix describes recalling information from a body of text or a document and answering questions about long documents, and the announcement describes uploading technical documentation, financial statements and literary works, so the only modality either source describes is text, and `modalities` is `[text]`. Neither source says anything about a reasoning mode or about distillation, so `reasoning-mode` and `distilled-from` are left empty.
- The announcement and the appendix say nothing about the pretraining data, the post-training procedure or the training of Claude 2.1 itself. The appendix points to the main model card, which describes the training of Claude 2 and of previous Claude models — a transformer trained via unsupervised learning, RLHF and Constitutional AI ([[Claude 2 Model Card]]) — but neither source says that Claude 2.1 was trained that way, so `data` and `post-training` are left empty.
- The appendix says Claude 2.1 builds on top of Claude 2.0 and is not a new base model, which is why `variant-of` names [[Claude 2]].
