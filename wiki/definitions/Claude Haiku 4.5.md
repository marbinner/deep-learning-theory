---
type: definition
kind: object
family: trained-model
summary: "Anthropic's small hybrid reasoning language model of October 2025, which toggles between fast answers and extended thinking."
axis: architecture
source: "[[Claude Haiku 4.5 system card]]"
locator: "Abstract"
# Release
developer: Anthropic
released: "2025-10-15"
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
data: "A proprietary mix of publicly available information from the internet up to February 2025, non-public data from third parties, data provided by data-labeling services and paid contractors, data from Claude users who have opted in to have their data used for training, and data generated internally at Anthropic."
# Post-training
post-training: ["[[Reinforcement learning from human feedback]]", "[[Reinforcement learning from AI feedback]]"]
reasoning-mode: switchable
distilled-from:
review: draft
---

**Claude Haiku 4.5** is a large language model from Anthropic, released in October 2025 as a member of its small, fast model class, and a hybrid reasoning model: by default it answers a query at once, and a user may toggle on an extended thinking mode in which it spends more time considering its response before it answers and then shows its chain of thought ([[Claude Haiku 4.5 system card]]). The system card describes it as particularly effective at coding tasks and computer use, and records that it was deployed under the AI Safety Level 2 standard ([[Claude Haiku 4.5 system card]]). It takes text and images as input and returns text ([[Claude Haiku 4.5 model page]]), and its context window at release is 200,000 tokens ([[Claude Haiku 4.5 system card]]). It was trained on a proprietary mix of publicly available information from the internet up to February 2025, non-public data from third parties, data provided by data-labeling services and paid contractors, data from Claude users who opted in to training, and data generated internally at Anthropic, and after pretraining it underwent substantial post-training and fine-tuning with a variety of techniques, including reinforcement learning from human feedback and from AI feedback ([[Claude Haiku 4.5 system card]]).

```quote
This system card introduces Claude Haiku 4.5, a new hybrid reasoning large language model from Anthropic in our small, fast model class. The model has a combination of speed and intelligence that make it particularly effective at coding tasks and computer use.
```

## Remarks

- The card is a safety evaluation, not a technical report: it discloses no parameter count, no layer, width, head or vocabulary count, and no number of pretraining tokens, optimizer, schedule, batch size or number format of pretraining. These properties are left empty rather than filled from anything the card does not state.
- The card publishes no weights and names no licence, and the documentation lists the model as served on the Claude API, Amazon Bedrock (including its bedrock-runtime endpoint), Claude Models on Google Cloud, Microsoft Foundry and Claude Platform on AWS; `open-weights` is `no` and `license` is left empty.
- The release date is from Anthropic's model documentation, which gives 15 October 2025; the card is dated October 2025. The card gives the pretraining data as internet information up to February 2025, while the documentation gives a training-data cutoff of July 2025; `data` follows the card, which describes the pretraining data, and the two statements are kept apart.
- The card names both reinforcement learning from human feedback and from AI feedback as post-training methods; the wiki has an entry for the first and a planned entry for the second, so `post-training` links to both.
- The documentation gives the input and output as text and images in and text out, which is where `modalities` comes from; the card names computer use among the model's strengths but does not itself state which modalities the model takes.
- The card says that the model was trained to be context-aware and that the context window at release is 200K tokens, and the documentation gives the same 200K tokens; `context-length` records that.
