---
type: definition
kind: object
family: trained-model
summary: "Amazon's most intelligent model of December 2025, for highly complex multistep tasks: extended thinking at three intensity levels, built-in tools, a one-million-token context window; closed, in preview."
axis: architecture
source: "[[Nova 2 models announcement]]"
locator: "Announcement, paragraphs 1, 2, 3 and 4"
# Release
developer: Amazon
released: "2025-12-02"
open-weights: no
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

**Amazon Nova 2 Pro** is the most intelligent model of the Amazon Nova 2 generation, which AWS announced on 2 December 2025 and made available in Amazon Bedrock in preview ([[Nova 2 models announcement]]). The announcement describes it as built for highly complex, multistep tasks, and as able to be used for highly complex agentic tasks such as multi-document analysis, video reasoning and software migrations. With Nova 2 Lite it supports extended thinking with step-by-step reasoning and task decomposition, at three thinking intensity levels—low, medium and high—giving developers control over the balance of speed, intelligence and cost, and it offers built-in tools such as code interpreter and web grounding, supports remote MCP tools, and provides a one-million-token context window. It is in preview with early access available to all Amazon Nova Forge customers, through an AWS account team, and Amazon has not released its weights.

```quote
Today AWS announces Amazon Nova 2, our next generation of general models that deliver reasoning capabilities with industry-leading price performance. [...] Amazon Nova 2 Pro (Preview), our most intelligent model for highly complex, multistep tasks. [...] These models support extended thinking with step-by-step reasoning and task decomposition and include three thinking intensity levels—low, medium, and high—giving developers control over the balance of speed, intelligence, and cost. The models also offer built-in tools such as code interpreter and web grounding, support remote MCP tools, and provide a one-million-token context window for richer interactions. [...] Amazon Nova 2 Pro (Preview) can be used for highly complex agentic tasks such as multi-document analysis, video reasoning, and software migrations.
```

## Remarks

- The announcement is a product announcement and not a technical report: it states no parameter count, no architecture, no layer, width or head counts, no vocabulary size, no number of pretraining tokens, no optimizer, learning-rate schedule, batch size or number format, and no description of the training or post-training data or methods for Nova 2 Pro. Those properties are left empty rather than filled from anything the announcement does not state. It publishes no weights, so `open-weights` is `no` and `license` and `config` are left empty. The announcement names no model whose outputs trained Nova 2 Pro, so `distilled-from` is left empty.
- `released` is the date of the announcement, 2 December 2025, when the model became available in preview to Amazon Nova Forge customers through an AWS account team; the announcement gives no other date.
- `modalities` is left empty: the announcement does not list the inputs or outputs of Nova 2 Pro. It mentions video reasoning among the tasks, but that is a use, not a statement of what the model takes as input.
- `context-length` is 1000000: the announcement says the two Nova 2 models provide a one-million-token context window, which the property records as 1000000 tokens.
- `reasoning-mode` is left empty: the announcement says Nova 2 Pro supports extended thinking with three intensity levels, but does not say whether the model can be set not to reason, so the catalogue's `switchable` is not stated by the source. The announcement also gives no name to any post-training method for Nova 2 Pro, so `post-training` is left empty.
- The entry keeps the `architecture` axis that the family gives a trained model, but the announcement does not disclose the architecture itself, and every architectural property is left empty.