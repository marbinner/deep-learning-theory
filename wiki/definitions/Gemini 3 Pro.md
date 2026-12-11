---
type: definition
kind: object
family: trained-model
summary: "Google DeepMind's sparse mixture-of-experts, natively multimodal reasoning model of November 2025, with an optional Deep Think mode and a context window of up to one million tokens."
axis: architecture
source: "[[Gemini 3 Pro Model Card]]"
locator: "Model Information, Description; Architecture; Model Data"
# Release
developer: Google DeepMind
released: "2025-11"
open-weights: no
license:
modalities: [text, image, audio, video]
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
data: "a large-scale, diverse collection of data encompassing a wide range of domains and modalities, including publicly available web documents, text, code, images, audio (including speech and other audio types) and video"
# Post-training
post-training:
reasoning-mode: switchable
distilled-from:
review: draft
---

**Gemini 3 Pro** is a natively multimodal reasoning model from Google DeepMind, released in November 2025 and the model on which the later models of the Gemini 3 Pro family are based. Its model card calls it a sparse mixture-of-experts, transformer-based model with native support for text, vision and audio inputs; it takes text, images, audio and video and returns text, with a context window of up to one million tokens and an output of 64K tokens. It is not a modification or a fine-tune of a prior model, and it has a Deep Think mode, an optional setting that the card says is designed to enhance complex problem-solving performance at inference time. The card reports that the pre-training data were a large-scale collection of web documents, text, code, images, audio and video, that the post-training data were instruction-tuning, reinforcement-learning and human-preference data, that the model was trained with reinforcement-learning techniques that can leverage multi-step reasoning, problem-solving and theorem-proving data, that it was trained on Google's Tensor Processing Units with JAX and ML Pathways, and that its knowledge cutoff is January 2025.

```quote
Gemini 3 Pro is the next generation in the Gemini series, a suite of highly-capable, natively multimodal, reasoning models. Gemini 3 Pro is now Google’s most advanced model for complex tasks, and can comprehend vast datasets and challenging problems from different information sources, including text, audio, images, video, and entire code repositories. Gemini 3 Pro now features Deep Think mode, an optional setting designed to enhance complex problem-solving performance at time of inference.
```

## Remarks

- The card discloses no parameter count, layer count, width, feed-forward width, head count, vocabulary, number of experts or active experts, number of training tokens, optimizer, learning-rate schedule, batch size or number format, and it publishes no configuration file and no weights. Those properties are left empty rather than filled from anything the card does not state.
- The card calls the model a sparse mixture-of-experts transformer and says that sparse MoE models route each token to a subset of experts, but it names no attention mechanism, no positional encoding and no routing rule. The catalogue has an entry for multi-head attention and planned entries for several routing schemes, and none of them is named here: `token-mixer`, `positional-encoding` and `routing` are left empty.
- The card gives the context window as "up to 1M" tokens and the output as "64K token"; `context-length` records the first, and the catalogue has no property for the length of an output.
- The card names supervised fine-tuning and "reinforcement learning from human and critic feedback" among its mitigations, and instruction-tuning, reinforcement-learning and human-preference data in its post-training dataset, but it names no algorithm for the reinforcement learning and does not say reinforcement learning from human feedback. The catalogue has no entry for the methods the card names, so `post-training` is left empty.
- The card states no licence and releases no weights, so `license` is empty and `open-weights` is `no`.
- The copy read is the card updated in May 2026, which records the model's release as November 2025; the evaluation results in it are those of November 2025.
