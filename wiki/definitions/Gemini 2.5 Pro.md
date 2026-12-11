---
type: definition
kind: object
family: trained-model
summary: "Google DeepMind's closed mixture-of-experts model of March 2025, which reasons before it answers, takes text, image, audio and video as input and holds a context of one million tokens."
axis: architecture
source: "[[comanici2025gemini]]"
locator: "Section 2.1"
# Release
developer: Google DeepMind
released: "2025-03"
open-weights: false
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
data: Publicly available web documents, code, images, audio and video, with a cutoff date of January 2025
# Post-training
post-training: ["[[Reinforcement learning from human feedback]]", "[[Reinforcement learning with verifiable rewards]]"]
reasoning-mode: always
distilled-from:
review: draft
---

**Gemini 2.5 Pro** is Google DeepMind's closed sparse mixture-of-experts Transformer, which takes text, images, audio and video as input, holds a context of one million tokens, and reasons before it answers: it is a thinking model, trained by reinforcement learning to spend additional computation at inference time, which decides for itself how long to think and can be held to a thinking budget that the caller sets ([[comanici2025gemini]]). Its pretraining data are publicly available web documents, code, images, audio and video with a cutoff date of January 2025, and its post-training has supervised fine-tuning, reward-modelling and reinforcement-learning stages, with verifiable and model-based generative rewards ([[comanici2025gemini]]). The report discloses no parameter count, depth, width, number of experts or attention mechanism for the model, and no weights of it are published; its evaluations were run with the AI Studio API, and external safety-testing groups were given black-box testing access to a preview of the model on AI Studio ([[comanici2025gemini]]).

```quote
The Gemini 2.5 models are sparse mixture-of-experts (MoE) (Clark et al., 2022; Du et al., 2021; Fedus et al., 2021; Lepikhin et al., 2020; Shazeer et al., 2017; Roller et al., 2021; Riquelme et al., 2021; Jiang et al., 2024) transformers (Vaswani et al., 2017) with native multimodal support for text, vision, and audio inputs. Sparse MoE models activate a subset of model parameters per input token by learning to dynamically route tokens to a subset of parameters (experts); this allows them to decouple total model capacity from computation and serving cost per token.
```

## Remarks

- The report gives no parameter count, depth, width, number of experts, attention mechanism, activation, normalization or routing for any model of the family, so every property of the Attention, feed-forward and residual-stream groups, and every property of the Size group but the context length, is left empty. It gives no optimizer, learning rate, batch size, precision or number of training tokens either.
- The report gives the context length as "up to 1M tokens", and Table 1 as 1M, not to the unit; the entry records 1,000,000.
- Table 1 of the report marks the thinking of Gemini 2.5 Pro as "Dynamic", and Section 2.5 says that the model decides for itself how long to think and that a thinking budget can be set. The report does not say that thinking can be turned off for this model, so `reasoning-mode` records `always`; it calls Gemini 2.5 Flash, by contrast, the hybrid reasoning model with a controllable thinking budget.
- The report gives no release date: it names the model `Gemini 2.5 Pro Exp 03-25` in a stream dated 28 March 2025 (Section 4) and `Gemini 2.5 Pro Preview 03-25` in Section 5.7, and the entry records March 2025 from those names.
- No weights and no licence for them are published. The report describes the model's evaluations as run with the AI Studio API (Section 3.1), and external safety-testing groups as given black-box testing access to Gemini 2.5 Pro (Preview 05-06) on AI Studio (Section 5.8); the entry records `open-weights: false` and leaves `license` empty.
