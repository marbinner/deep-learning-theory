---
type: definition
kind: object
family: trained-model
summary: "OpenAI's largest and most knowledgeable model of February 2025, a research preview built on GPT-4o that scales unsupervised pre-training further; closed, with no architecture disclosed."
axis: architecture
source: "[[GPT-4.5 System Card]]"
locator: "Section 1"
# Release
developer: OpenAI
released: "2025-02-27"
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
data: "Pre-trained and post-trained on a mix of publicly available data, proprietary data from data partnerships, and custom datasets developed in-house, with filtering to maintain data quality and mitigate potential risks."
# Post-training
post-training: "[[Reinforcement learning from human feedback]]"
reasoning-mode: none
distilled-from:
review: draft
---

**GPT-4.5** is OpenAI's largest and most knowledgeable model as of February 2025, released on 27 February 2025 as a research preview that builds on [[GPT-4o]] and scales pre-training further, designed to be more general-purpose than OpenAI's STEM-focused reasoning models ([[GPT-4.5 System Card]], Section 1). OpenAI trained it with new supervision techniques combined with traditional methods like supervised fine-tuning and reinforcement learning from human feedback ([[Reinforcement learning from human feedback|RLHF]]), similar to those used for GPT-4o ([[GPT-4.5 System Card]], Section 1), and pre-trained and post-trained it on a mix of publicly available data, proprietary data from data partnerships and custom datasets developed in-house ([[GPT-4.5 System Card]], Section 2). The announcement adds that GPT-4.5 does not think before it responds, which makes its strengths particularly different from those of reasoning models like OpenAI o1 ([[GPT-4.5 announcement]], Stronger reasoning on the horizon), and that in the API it supports vision capabilities through image inputs ([[GPT-4.5 announcement]], How to use GPT-4.5 in the API). The system card and the announcement disclose no parameter count, no layer or width, no attention configuration, no context length, no number of pretraining tokens, and no optimizer, schedule, batch size or number format for it, and publish no weights of it.

```quote
We're releasing a research preview of OpenAI GPT-4.5, our largest and most knowledgeable model yet. Building on GPT-4o, GPT-4.5 scales pre-training further and is designed to be more general-purpose than our powerful STEM-focused reasoning models. We trained it using new supervision techniques combined with traditional methods like supervised fine-tuning (SFT) and reinforcement learning from human feedback (RLHF), similar to those used for GPT-4o.
```

## Remarks

- The system card is a safety evaluation, not a technical report: it gives no parameter count, no layer, width or head count, no vocabulary size, no context length and no number of pretraining tokens, and it names no optimizer, learning-rate schedule, batch size or number format. Those properties are left empty rather than filled from anything the card does not state.
- The card names supervised fine-tuning and reinforcement learning from human feedback as the traditional post-training methods it combines with new supervision techniques, so `post-training` links to the entry for RLHF; the catalogue has no entry for supervised fine-tuning, and the card does not say which reinforcement learning algorithm trains the policy, so none is named.
- The card's "new, scalable alignment techniques that enable training larger and more powerful models with data derived from smaller models" (Section 2) name no algorithm the catalogue holds, and the card does not say that GPT-4.5 itself was distilled from another model, so `distilled-from` is left empty.
- `reasoning-mode` is `none`: the announcement says GPT-4.5 does not think before it responds, and names the reasoning models o1 and [[o3-mini]] as the other paradigm; the card itself names no reasoning model, and says only that GPT-4.5 is designed to be more general-purpose than OpenAI's STEM-focused reasoning models.
- `modalities` records text and image: the card evaluates refusal on combined text and image content (Section 3.1.1), and the announcement says the API supports vision capabilities through image inputs. The announcement says GPT-4.5 does not support Voice Mode, video and screensharing in ChatGPT, so no other modality is listed.
- The card publishes no weights, no download and no licence, so `open-weights` is `no` and `license` is left empty; the announcement describes the model as served through ChatGPT and the API, and there is no Hugging Face repository for it, so `config` is empty.
- The card is dated 27 February 2025, the day of the release it accompanies, and the announcement gives the same date, so `released` is "2025-02-27".
- The card asks to be cited as "OpenAI (2025)"; its authorship section lists foundational contributors, core contributors, contributors and leadership under research, scaling, safety systems and deployment, and the paper note gives the corporate author that the card's own title page and citation instruction name.