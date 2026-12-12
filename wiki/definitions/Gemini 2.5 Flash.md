---
type: definition
kind: object
family: trained-model
summary: "Google DeepMind's closed sparse mixture-of-experts model of June 2025, a hybrid reasoning model with a controllable thinking budget that takes text, image, audio and video as input and holds a context of one million tokens."
axis: architecture
source: "[[comanici2025gemini]]"
locator: "Section 2.1"
# Release
developer: Google DeepMind
released: "2025-06"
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
reasoning-mode: switchable
distilled-from:
review: draft
---

**Gemini 2.5 Flash** is Google DeepMind's closed sparse mixture-of-experts Transformer, which the report calls its hybrid reasoning model with a controllable thinking budget: it can think before it answers or answer directly, and the caller sets the thinking budget ([[comanici2025gemini]]). It takes text, images, audio and video as input, returns text, and holds a context of one million tokens; it was pretrained on publicly available web documents, code, images, audio and video with a cutoff date of January 2025, and its post-training has supervised fine-tuning, reward-modelling and reinforcement-learning stages with verifiable and model-based generative rewards, as for the rest of the family ([[comanici2025gemini]]). Like the smaller models of the series it was trained by distillation from a larger model, but the report names no teacher, so the entry names none either. The report discloses no parameter count, depth, width, number of experts or attention mechanism for it, publishes no weights, and ran its evaluations with the AI Studio API; external safety-testing groups were given access to Gemini 2.5 Pro but not to the Flash models ([[comanici2025gemini]]).

```quote
The Gemini 2.5 models are sparse mixture-of-experts (MoE) (Clark et al., 2022; Du et al., 2021; Fedus et al., 2021; Lepikhin et al., 2020; Shazeer et al., 2017; Roller et al., 2021; Riquelme et al., 2021; Jiang et al., 2024) transformers (Vaswani et al., 2017) with native multimodal support for text, vision, and audio inputs. [...] The smaller models in the Gemini 2.5 series — Flash size and below — use distillation (Hinton et al., 2015; Anil et al., 2018), as was done in the Gemini 1.5 series (Gemini Team, 2024).
```

## Remarks

- The report gives no parameter count, depth, width, number of experts, attention mechanism, activation, normalization or routing for any model of the family, so every property of the Attention, feed-forward and residual-stream groups, and every property of the Size group but the context length, is left empty. It gives no optimizer, learning rate, batch size, precision or number of training tokens either.
- Table 1 gives the context length of both 2.5 models as 1M, and the entry records 1,000,000.
- Section 1 calls Gemini 2.5 Flash "our hybrid reasoning model with a controllable thinking budget", and Table 1 marks its thinking as "Dynamic": the model can think or answer directly and the thinking budget can be set, so `reasoning-mode` records `switchable`.
- Section 2.1 says the smaller models of the series, Flash size and below, use distillation, but names no teacher model; `distilled-from` is left empty, and the distillation is named in the statement and here. The catalogue has no value for distillation, so `post-training` names the reinforcement-learning methods the report names for the family: verifiable rewards, which the catalogue records as [[Reinforcement learning with verifiable rewards]], and the human feedback behind the reward model that the safety section of the report describes.
- The report names no release date for Gemini 2.5 Flash. The entry records June 2025, from the date the Google Gemini API documentation gives for the general availability of `gemini-2.5-flash` (June 17, 2025), which I opened; the report itself was first posted on arXiv on July 7, 2025.
- No weights and no licence for them are published. The report describes the model's evaluations as run with the AI Studio API (Section 3.1), and its External Safety Testing Program as carried out on the Pro models only, with no external safety testing on the Flash models (Section 5.8); the entry records `open-weights: false` and leaves `license` empty.
