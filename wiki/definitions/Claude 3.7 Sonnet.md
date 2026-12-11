---
type: definition
kind: object
family: trained-model
summary: "Anthropic's hybrid reasoning model of February 2025, whose extended thinking can be switched on and off."
axis: architecture
source: "[[Claude 3.7 Sonnet and Claude Code]]"
locator: "Section \"Claude 3.7 Sonnet: Frontier reasoning made practical\""
# Release
developer: Anthropic
released: "2025-02-24"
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
data: "A proprietary mix of publicly available information on the internet through November 2024, non-public third-party data, data from labeling services and paid contractors, and data generated internally."
# Post-training
post-training: "[[Reinforcement learning from human feedback]]"
reasoning-mode: switchable
distilled-from:
review: draft
---

**Claude 3.7 Sonnet** is a hybrid reasoning language model in Anthropic's Claude 3 family, released on 24 February 2025, with a switchable extended thinking mode: in standard mode it answers concisely, and with extended thinking enabled it writes a chain of [[Chain of thought|thought]] before its answer and can be told how many tokens to spend on it ([[Claude 3.7 Sonnet System Card]], Section 1.2; [[Claude 3.7 Sonnet and Claude Code]]). In standard mode it is an upgraded version of Claude 3.5 Sonnet ([[Claude 3.7 Sonnet and Claude Code]]). It takes text and images and returns text, with a context window of 200,000 tokens ([[Models overview]]). Its pretraining data is a proprietary mix of publicly available information on the internet through November 2024, non-public third-party data, data from labeling services and contractors, and internally generated data, and its knowledge cutoff is the end of October 2024 ([[Claude 3.7 Sonnet System Card]], Section 1.1). It was post-trained with human feedback techniques and with Constitutional AI, which aligns the model with human values during reinforcement learning by specifying rules and principles ([[Claude 3.7 Sonnet System Card]], Section 1.1).

```quote
Claude 3.7 Sonnet embodies this philosophy in several ways. First, Claude 3.7 Sonnet is both an ordinary LLM and a reasoning model in one: you can pick when you want the model to answer normally and when you want it to think longer before answering. In the standard mode, Claude 3.7 Sonnet represents an upgraded version of Claude 3.5 Sonnet. In extended thinking mode, it self-reflects before answering, which improves its performance on math, physics, instruction-following, coding, and many other tasks. [...] Second, when using Claude 3.7 Sonnet through the API, users can also control the budget for thinking: you can tell Claude to think for no more than N tokens, for any value of N up to its output limit of 128K tokens.
```

## Remarks

The system card and the documentation page give no parameter count, architecture, layer or head counts, vocabulary size, number of pretraining tokens or configuration file, so those properties are left empty. The model is offered on all Claude plans, the Claude Developer Platform, Amazon Bedrock and Google Cloud's Vertex AI ([[Claude 3.7 Sonnet and Claude Code]]).