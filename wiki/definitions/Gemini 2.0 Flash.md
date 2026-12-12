---
type: definition
kind: object
family: trained-model
summary: "Google DeepMind's natively multimodal sparse mixture-of-experts Transformer of December 2024, which takes text, images, audio and video and holds a context of 1,048,576 tokens."
axis: architecture
source: "[[Gemini 2.0 Flash Model Card]]"
locator: "Model Information, Description and Architecture; Model Data"
# Release
developer: Google DeepMind
released: "2024-12"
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
context-length: 1048576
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
data: "Publicly available web documents, code, images, audio and video"
# Post-training
post-training: ["[[Reinforcement learning from human feedback]]"]
reasoning-mode: none
distilled-from:
review: draft
---

**Gemini 2.0 Flash** is Google DeepMind's natively multimodal model of the Gemini 2.0 family, a sparse mixture-of-experts Transformer that takes text, images, audio and video as input and returns text, with a context window of 1,048,576 tokens and an output of 8,192 tokens ([[Gemini 2.0 Flash Model Card]]). It improves on Gemini 1.5 Flash at similar speeds, and the Gemini 2.5 report calls it the family's fast and cost-efficient non-thinking model for everyday tasks ([[Gemini 2.0 Flash Model Card]]; [[comanici2025gemini]]). Its pretraining data were publicly available web documents, code, images, audio and video, and its post-training data were vetted instruction-tuning data with human-preference and tool-use data; its knowledge cutoff was June 2024 ([[Gemini 2.0 Flash Model Card]]). It was trained on Google's Tensor Processing Units with JAX and ML Pathways, and the card names supervised fine-tuning and reinforcement learning from human and critic feedback among its mitigations ([[Gemini 2.0 Flash Model Card]]). The card publishes no weights and states no licence, and it discloses no parameter count, depth, width, number of experts, attention mechanism, activation, normalization or positional encoding ([[Gemini 2.0 Flash Model Card]]).

```quote
Gemini 2.0 Flash is a member of the Gemini 2.0 series of models, a suite of highly-capable, natively multimodal models designed to power a new era of agentic systems. Gemini 2.0 Flash improves upon the Gemini 1.5 Flash model and offers enhanced quality at similar speeds. [...] The Gemini 2.0 series builds upon the sparse Mixture-of-Experts (MoE) Transformer architecture (Clark et al., 2020; Fedus et al., 2021; Lepikhin et al., 2020; Riquelme et al., 2021; Shazeer et al., 2017; Zoph et al., 2022) used in Gemini 1.5. Key enhancements in Gemini 2.0 include refined architectural design and novel optimization methods, leading to substantial improvements in training stability and computational efficiency.
```

## Remarks

- The card is dated 15 April 2025 and describes the generally available model, which its evaluation table labels "Gemini 2.0 Flash (GA)"; the model was first made available as an experimental model on 11 December 2024 ([[Introducing Gemini 2.0]]), and `released` records that month.
- The card gives the context window as 1,048,576 tokens and the output as 8,192 tokens; the catalogue has a property for the context length and none for the length of an output.
- The card calls the architecture a sparse mixture-of-experts Transformer and names no attention mechanism, positional encoding, normalization, activation function, routing rule, number of experts, depth, width, parameter count, number of training tokens, optimizer, learning-rate schedule, batch size or number format. `token-mixer`, `positional-encoding`, `normalization`, `activation`, `routing`, `experts` and the size and pretraining properties are left empty, and empty means that the source does not state them.
- The card builds the architecture on the mixture-of-experts Transformer, but the catalogue's [[Mixture of experts layer]] is a definition without a family and so not an entry of the catalogue; no property of the family names the layer, so the statement is the only place the entry records it.
- The card names supervised fine-tuning and "reinforcement learning from human and critic feedback" among the mitigations that run through pre-training, post-training and deployment, and its post-training data include human-preference data; `post-training` records [[Reinforcement learning from human feedback]] for the human feedback, and the card names no further algorithm for it. The catalogue has no entry for supervised fine-tuning of a family that `post-training` takes, so it is not recorded there.
- The card publishes no weights, states no licence and gives no configuration file, so `open-weights` is false and `license` and `config` are empty.
- `reasoning-mode` is `none`: the Gemini 2.5 report calls Gemini 2.0 Flash the family's "fast and cost-efficient non-thinking model for everyday tasks" ([[comanici2025gemini]]). The separately released Gemini 2.0 Flash Thinking is another model and is not this entry.
- The card gives the knowledge cutoff as June 2024, and the Gemini 2.5 report gives the pretraining cutoff of the 2.0 models as June 2024 ([[comanici2025gemini]]).
- The card is a PDF that the tool cannot read, so the passage quoted above was copied from the PDF by hand, and no machine check compares it with the paper.
