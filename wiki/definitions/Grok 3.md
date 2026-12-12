---
type: definition
kind: object
family: trained-model
summary: "xAI's multimodal model of February 2025, trained on the Colossus supercluster, which can reason before it answers and holds a context of one million tokens."
axis: architecture
source: "[[Grok 3 Beta announcement|xAI 2025]]"
locator: "Next-Generation Intelligence from xAI; Thinking Harder: Test-time Compute and Reasoning; Pretraining on a Massive Scale; What's Next for Grok 3?"
# Release
developer: xAI
released: "2025-02-19"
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
reasoning-mode: switchable
distilled-from:
review: draft
---

**Grok 3** is xAI's multimodal model of February 2025, which takes text, images and video and can reason before it answers; it was released in beta on 19 February 2025 and made available to X Premium and Premium+ users on X and on Grok.com, with both it and Grok 3 mini still in training ([[Grok 3 Beta announcement|xAI 2025]], Next-Generation Intelligence from xAI; What's Next for Grok 3?). It was trained on xAI's Colossus supercluster with 10 times the compute of previous state-of-the-art models, and its reasoning was refined by large-scale reinforcement learning, so that Grok 3 (Think) can spend from a few seconds to several minutes on a problem, correcting errors and exploring alternatives, while with reasoning turned off Grok 3 gives instant responses ([[Grok 3 Beta announcement|xAI 2025]], Next-Generation Intelligence from xAI; Thinking Harder: Test-time Compute and Reasoning; Pretraining on a Massive Scale). It holds a context window of one million tokens, eight times larger than xAI's previous models, and it excels in image understanding (MMMU) and video understanding (EgoSchema) ([[Grok 3 Beta announcement|xAI 2025]], Pretraining on a Massive Scale). Grok 3 reached an Elo score of 1402 in the Chatbot Arena, and an early version of it under the codename `chocolate` topped the LMArena Chatbot Arena leaderboard ([[Grok 3 Beta announcement|xAI 2025]], Next-Generation Intelligence from xAI; Pretraining on a Massive Scale). The announcement discloses no parameter count, architecture, training-token count or data mix, and it publishes no weights or licence.

```quote
We are pleased to introduce Grok 3, our most advanced model yet: blending strong reasoning with extensive pretraining knowledge. Trained on our Colossus supercluster with 10x the compute of previous state-of-the-art models, Grok 3 displays significant improvements in reasoning, mathematics, coding, world knowledge, and instruction-following tasks.
```

## Remarks

- The announcement is a product announcement, not a technical report: it gives no parameter count, no number of layers, width, attention heads or key-value heads, no vocabulary size, no feed-forward width and no number of experts, and it names no attention mechanism, activation, normalization, connection or routing. Every property of the Size group but the context length, and every property of the Attention, Feed-forward and Residual-stream groups, is therefore left empty rather than filled from anything the announcement does not state.
- No weights and no configuration file are published, and the announcement names no licence, so `open-weights` is `no` and `license` and `config` are left empty.
- `modalities` lists text, image and video: the announcement says that Grok 3 excels in image understanding (MMMU) and video understanding (EgoSchema), and it says nothing of audio input.
- `context-length` is the one million tokens that the announcement gives, eight times the context of xAI's previous models. The announcement gives it as "1 million", not to the unit; the entry records 1,000,000.
- `reasoning-mode` is `switchable`: the announcement describes a standard Grok 3 and beta reasoning models Grok 3 (Think) and Grok 3 mini (Think), says that with reasoning turned off Grok 3 gives instant responses, and says that pressing the Think button uses its reasoning capabilities.
- `released` is the date of the announcement, 19 February 2025, on which it says that Grok 3 is now available to X Premium and Premium+ users; it also says that Grok 3 is being rolled out to all Grok users with usage limits in the coming days.
- `post-training` is left empty: the announcement says that the reasoning was refined by reinforcement learning at an unprecedented scale, but it names no algorithm of the catalogue, such as reinforcement learning from human feedback or group relative policy optimization.
- `training-tokens`, `data`, `optimizer`, `schedule`, `batch-size`, `precision` and `multi-token-prediction` are left empty: the announcement discloses none of them. It says only that the model was trained on the Colossus supercluster with 10 times the compute of previous state-of-the-art models, which fixes no number of tokens and no data mix.
- No figure of the wiki shows this page's subject, so the entry shows none.
