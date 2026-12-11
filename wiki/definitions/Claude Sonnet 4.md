---
type: definition
kind: object
family: trained-model
summary: "Anthropic's hybrid reasoning large language model of May 2025, deployed under the AI Safety Level 2 Standard."
axis: architecture
source: "[[Claude 4 system card]]"
locator: "Section 1, page 7"
# Release
developer: Anthropic
released: "2025-05"
open-weights:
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
data: "A proprietary mix of publicly available information on the Internet as of March 2025, non-public data from third parties, data from data-labeling services and paid contractors, data from Claude users who opted in, and data generated internally at Anthropic"
# Post-training
post-training:
reasoning-mode: switchable
distilled-from:
review: draft
---

**Claude Sonnet 4** is a hybrid reasoning large language model from Anthropic, released in May 2025 together with Claude Opus 4. It answers either in a default, standard thinking mode or in an extended thinking mode, in which it spends more time reasoning through a problem, and the user toggles between the two. The card reports advanced capabilities in reasoning, visual analysis, computer use and tool use, and says that both models are particularly adept at complex computer coding tasks, which they can perform autonomously for sustained periods of time. Anthropic trained it on a proprietary mix of publicly available information on the Internet as of March 2025, non-public data from third parties, data provided by data-labeling services and paid contractors, data from Claude users who have opted in to have their data used for training, and data generated internally at Anthropic, and elicited helpful, honest and harmless responses with a variety of techniques including human feedback, Constitutional AI and the training of selected character traits. It deployed Claude Sonnet 4 under its AI Safety Level 2 Standard, where Claude Opus 4 went to the AI Safety Level 3 Standard, and reports that Claude Sonnet 4 showed more modest improvements over Claude Sonnet 3.7 than Claude Opus 4 did and remained below the ASL-3 thresholds of concern.

```quote
Claude Opus 4 and Claude Sonnet 4 are two new hybrid reasoning large language models from Anthropic. They have advanced capabilities in reasoning, visual analysis, computer use, and tool use.
```

## Remarks

- The card covers Claude Opus 4 and Claude Sonnet 4 together; this entry is for Sonnet 4. It is dated May 2025 and was revised on 16 July 2025 and 2 September 2025 (Changelog, page 2).
- The card is a safety report and does not disclose the architecture of either model: it states no parameter count, depth, width, attention or feed-forward configuration, head count, vocabulary, context length or tied embeddings, and publishes no configuration file, so `config` and every number of the Size, Attention, Feed-forward and Residual stream groups are empty.
- The card does not say whether the weights are released and gives no licence for them, so `open-weights` and `license` are empty. It states no pretraining token count, optimizer, schedule, batch size, precision or multi-token-prediction objective, so those properties are empty too.
- The card reports visual analysis among the capabilities of both models (Section 1, page 7) and evaluates them on virology questions that "combined text statements with images" (Section 7.2.4.4, page 97), so `modalities` lists text and image.
- The card names human feedback, Constitutional AI and the training of selected character traits as the techniques that elicit helpful, honest and harmless responses. The wiki has no entry for Constitutional AI or for the training of character traits, and the card does not say that the human feedback trained a reward model, so `post-training` is empty; [[Reinforcement learning from human feedback]] is written, but naming it would claim more than the card says.
- The entry keeps the `architecture` axis that the family gives a trained model, but the card does not disclose the architecture itself, and every architectural property is left empty.
