---
type: definition
kind: object
family: trained-model
summary: "Anthropic's large language model of August 2025, an incremental update of Claude Opus 4 with improvements in reasoning quality, instruction-following and overall performance, deployed under the ASL-3 Standard."
axis: architecture
source: "[[Claude Opus 4.1 system card]]"
locator: "Section 1 and Section 1.1, page 4"
variant-of: "[[Claude Opus 4]]"
# Release
developer: Anthropic
released: "2025-08"
open-weights:
license:
modalities:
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
data:
# Post-training
post-training:
reasoning-mode: switchable
distilled-from:
review: draft
---

**Claude Opus 4.1** is a large language model from Anthropic, released in August 2025 as an updated version of [[Claude Opus 4]]; the system card addendum describes it as an incremental improvement over that model, with enhancements in reasoning quality, instruction-following and overall performance ([[Claude Opus 4.1 system card]]). The card reports evaluations in a standard thinking mode, which it calls the default Claude mode without extended thinking, and in an extended thinking mode. Like Claude Opus 4 it is deployed under the AI Safety Level 3 (ASL-3) Standard of Anthropic's Responsible Scaling Policy as a precautionary measure; the card states that it does not meet either criterion for being "notably more capable" than Claude Opus 4, so no new mandatory Responsible Scaling Policy evaluations were required, and that the voluntary automated evaluations it reports show incremental improvements consistent with that.

```quote
This system card addendum accompanies the release of Claude Opus 4.1, an updated version of Claude Opus 4, a large language model developed by Anthropic. [...] Claude Opus 4.1 represents incremental improvements over Claude Opus 4, with enhancements in reasoning quality, instruction-following, and overall performance.
```

## Remarks

- The system card is an addendum to the Claude 4 system card published in May 2025, and refers to that document for the evaluation methodologies, threat models and testing frameworks. It is dated August 2025 and was revised on 15 September 2025 (Changelog, page 2).
- It states no parameter count, architecture, layer or head count, width, feed-forward configuration, vocabulary size, context length, pretraining token count, optimizer, schedule, batch size or precision, and publishes no configuration file, no weights and no licence, so those properties, including `open-weights` and `license`, are empty.
- It does not state the input modalities. It reports evaluations of computer use, in which the model observes a computer screen, but it does not say that the model takes images as input, so `modalities` is empty.
- It names harmlessness training and specialized reinforcement learning training among the safeguards against malicious computer use and prompt injection, but not the post-training method that produced the model; the wiki has no entry for those safeguard trainings, so `post-training` is empty.
- The card calls the model an updated version of Claude Opus 4, which is why `variant-of` names [[Claude Opus 4]].
- The entry keeps the `architecture` axis that the family gives a trained model, but the card does not disclose the architecture itself, and every architectural property is left empty.
