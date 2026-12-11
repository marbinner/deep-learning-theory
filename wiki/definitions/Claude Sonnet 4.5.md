---
type: definition
kind: object
family: trained-model
summary: Anthropic's hybrid reasoning language model of September 2025, which toggles between fast answers and extended thinking.
axis: architecture
source: "[[Anthropic 2025 system card]]"
locator: "Abstract"
# Release
developer: Anthropic
released: "2025-09"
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
data: "A proprietary mix of publicly available information on the Internet as of July 2025, non-public data from third parties, data from data-labeling services and paid contractors, data from Claude users who opted in to training, and data generated internally at Anthropic."
# Post-training
post-training: "[[Reinforcement learning from human feedback]]"
reasoning-mode: switchable
distilled-from:
review: draft
---

**Claude Sonnet 4.5** is a large language model from Anthropic, released in September 2025 as a hybrid reasoning model: a user toggles between a default mode of fast responses and an extended thinking mode in which the model writes out a chain of thought that shows its reasoning. The system card reports particular strengths in software coding, in agentic tasks in which the model runs in a loop and uses tools, and in computer use, and says that the model was trained on a proprietary mix of publicly available information on the Internet as of July 2025 together with non-public data from third parties, data from data-labeling services and paid contractors, data from users who opted in to training, and data generated internally at Anthropic, and then post-trained with reinforcement learning from human feedback and from AI feedback. Anthropic deployed it under its AI Safety Level 3 standard.

```quote
In this system card, we introduce Claude Sonnet 4.5, a new hybrid reasoning large language model from Anthropic with strengths in coding, agentic tasks, and computer use. We detail a very wide range of evaluations run to assess the model's safety and alignment.
```

## Remarks

- The card is a safety evaluation and discloses no architecture, parameter count, context length, training-token count or optimizer: the only context window it names is the 200k tokens of one agentic evaluation, and it does not say whether that is a limit of the model. The properties that would hold these numbers are left empty. It is not a technical report.
- The card publishes no weights, licence or download and describes the model as deployed, so `open-weights` is `no` and `license` is left empty.
- The post-training section of the card names reinforcement learning from human feedback and from AI feedback; the wiki has an entry for the first and none, written or planned, for the second, so `post-training` names only the first.
- The card evaluates the model on questions that "contained text statements with images" (Section 9.2.4.2) and reports computer use among the model's strengths (Section 1), so the model is recorded as taking text and image inputs.
