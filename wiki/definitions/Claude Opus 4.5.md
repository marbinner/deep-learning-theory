---
type: definition
kind: object
family: trained-model
summary: "Anthropic's hybrid-reasoning language model of November 2025, released under its ASL-3 Standard and described in its system card."
axis: architecture
source: "[[anthropic2025system.md]]"
locator: "Section 1 and Section 1.1.2"
# Release
developer: Anthropic
released: "2025-11"
open-weights: false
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
data: "a proprietary mix of publicly available internet data up to May 2025, non-public third-party data, data from labeling services and paid contractors, data from users who opted in, and data generated internally at Anthropic"
# Post-training
post-training: "[[Reinforcement learning from human feedback]]"
reasoning-mode: switchable
distilled-from:
review: draft
---

**Claude Opus 4.5** is a large language model from Anthropic, released in November 2025, which takes text and images as input. It is a hybrid reasoning model: a user toggles between a default mode, in which it answers at once, and an extended thinking mode, in which it deliberates longer, and an effort parameter controls how extensively it reasons about a prompt, over all tokens including thinking tokens, function calls, function results and user-facing blocks ([[anthropic2025system.md]]). Anthropic states that the model was trained on a proprietary mix of publicly available internet data up to May 2025, non-public third-party data, data from labeling services and paid contractors, data from users who opted in to have their data used for training, and data generated internally, and that after pretraining it underwent substantial post-training and fine-tuning involving a variety of techniques, including reinforcement learning from human feedback and reinforcement learning from AI feedback.

```quote
Claude Opus 4.5 is a new large language model developed by Anthropic. [...] Claude Opus 4.5 is a hybrid reasoning model, similar in setup to every Claude model since (and including) Claude Sonnet 3.7. This means that users can toggle between a default mode, where the model rapidly produces an answer, and an “extended thinking” mode, in which the model deliberates longer before responding.
```

## Remarks

- The system card discloses no parameter count, no width, depth, head count or feed-forward configuration, no number of pretraining tokens, and no optimizer, schedule, batch size or number format of pretraining, and it publishes no weights and names no licence. These properties are left empty rather than filled from anything the card does not state.
- Every result in Table 2.3.A was run with a 200k-token context window and a 64k-token thinking budget, default effort and default sampling settings, except where a footnote says otherwise; the card reports other capability evaluations, such as SpreadsheetBench and FigQA, under different settings.
- The longest context the card reports the model being run with is 1,000,000 tokens, in the FinanceAgent evaluation (Section 2.13); the 200k-token window above is the setting of the Table 2.3.A results and is not a stated maximum.
- The card calls the model a frontier model whose capabilities are most prominent in software engineering and in tool and computer use, and states that it was released under the AI Safety Level 3 Standard (Abstract; Section 1.2.3).
- Its post-training is described as involving "a variety of techniques including reinforcement learning from human feedback (RLHF) and reinforcement learning from AI feedback"; the catalogue has an entry for the first of these only.