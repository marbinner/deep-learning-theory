---
type: definition
kind: object
family: trained-model
summary: "xAI's model of July 2025, post-trained with reinforcement learning at pretraining scale, with native tool use, a 256k-token context window in its API and a Heavy variant with parallel test-time compute."
axis: architecture
source: "[[Grok 4 announcement]]"
locator: "Scaling Up Reinforcement Learning; Grok 4 API"
# Release
developer: xAI
released: "2025-07-09"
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
context-length: 256000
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

**Grok 4** is a large language model from xAI, released on July 9, 2025, whose reinforcement learning ran on the Colossus cluster, xAI's 200,000-GPU cluster, to refine its reasoning abilities at a pretraining scale, on over an order of magnitude more compute than previously. It was trained with reinforcement learning to use tools, such as a code interpreter and web browsing, and to search X with keyword and semantic search tools and view media, and xAI released Grok 4 Heavy, a variant that uses parallel test-time compute, which the announcement says allows Grok to consider multiple hypotheses at once. The Grok 4 API gives frontier multimodal understanding, a 256,000-token context window, and advanced reasoning capabilities to tackle complex tasks across text and vision, with real-time data search across X, the web and various news sources.

```quote
For Grok 4, we utilized Colossus, our 200k GPU cluster, to run reinforcement learning to refine Grok’s reasoning abilities at a pretraining scale. [...] Grok 4 API empowers developers with frontier multimodal understanding, a 256k context window, and advanced reasoning capabilities to tackle complex tasks across text and vision.
```

## Remarks

- The announcement discloses no architecture, parameter count, layer or head counts, vocabulary size, pretraining-token count, optimizer, schedule, batch size or precision, and it publishes no weights and names no licence; those properties are left empty rather than filled from anything the announcement does not state.
- The announcement names no pretraining data mix. It says only that the verifiable training data was expanded from primarily math and coding data to many more domains, which describes the reinforcement learning data, not the pretraining data, so `data` is left empty.
- `post-training` is left empty: the announcement describes reinforcement learning that refines reasoning abilities at a pretraining scale, but names no method that the catalogue has an entry for, such as reinforcement learning from human feedback or group relative policy optimization.
- `reasoning-mode` is left empty: the announcement does not say whether a user can choose whether Grok 4 thinks at length before answering, though it trained it to consider multiple hypotheses at once in Grok 4 Heavy.
- `modalities` lists text and image: the announcement says the API tackles tasks across text and vision, and describes a Voice Mode in which Grok can see what the user sees; it does not state whether the model takes audio as input.
- `context-length` is the 256,000 tokens of the Grok 4 API, as the announcement names them.
- The announcement evaluates Grok 4 on Humanity's Last Exam, ARC-AGI V2, GPQA, LiveCodeBench, USAMO'25, HMMT'25 and AIME'25, and Grok 4 Heavy on Humanity's Last Exam and USAMO'25, and reports 15.9% on ARC-AGI V2, 61.9% on USAMO'25 for Grok 4 Heavy and 50.7% on the Humanity's Last Exam text-only subset for Grok 4 Heavy (Frontier Intelligence); its Humanity's Last Exam charts give 44.4 for Grok 4 Heavy and 38.6 for Grok 4 on the full set with python and search tools.