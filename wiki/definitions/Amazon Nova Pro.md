---
type: definition
kind: object
family: trained-model
summary: "Amazon's closed multimodal model of December 2024, built for contexts of up to 300k tokens."
axis: architecture
source: "[[amazonagi2025nova]]"
locator: "Sections 1.1 and 2.3"
# Release
developer: Amazon
released: "2024-12"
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
context-length: 300000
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
data: "A mixture of large amounts of multilingual and multimodal data from a variety of sources, including licensed data, proprietary data, open source datasets and publicly available data where appropriate, curated from over 200 languages."
# Post-training
post-training: "[[Proximal policy optimization]]"
reasoning-mode:
distilled-from:
review: draft
---

**Amazon Nova Pro** is a multimodal language model of Amazon's Nova family, released in December 2024 and offered through Amazon Bedrock. The report calls it "a highly-capable multimodal model with the best combination of accuracy, speed, and cost for a wide range of tasks" ([[amazonagi2025nova]]). With Nova Lite it takes text, images, documents and video as input and generates text as output, and with Nova Lite it is one of the two models the report says are "the first to offer video understanding capabilities on Amazon Bedrock" ([[amazonagi2025nova]]). It is based on the [[Transformers|Transformer]] architecture and supports a context length of 300k tokens; its pretraining used a mixture of large amounts of multilingual and multimodal data from a variety of sources, including licensed, proprietary and open source data and publicly available data where appropriate, curated from over 200 languages, and its post-training went through iterative fine-tuning stages of supervised fine-tuning, reward-model training from human preference data, and learning from human preferences by methods like direct preference optimization and proximal policy optimization ([[amazonagi2025nova]]). Neither the announcement nor the report releases the model's weights or names a licence for it, and the report gives no parameter count, no layer, width, head or vocabulary counts, no number of pretraining tokens, no optimizer, schedule, batch size or precision.

```quote
Amazon Nova Pro is a highly-capable multimodal model with the best combination of accuracy, speed, and cost for a wide range of tasks. [...] Our multimodal models, Amazon Nova Pro and Lite, take text, images, documents, and video as input and generate text as output. [...] Amazon Nova Micro, Lite, and Pro models support context lengths of 128k, 300k, and 300k tokens, respectively.
```

## Remarks

- `released` is December 2024, the month Amazon announced the Nova family in Amazon Bedrock on 3 December 2024 (the announcement, [[Amazon Nova announcement]]); the technical report itself is dated June 2025 and gives no release date of its own. Neither the announcement nor the report publishes weights and neither names a licence, so `open-weights` is `no` and `license` is left empty; the report gives no configuration file, so `config` is left empty.
- `modalities` names what the model takes as input: the report says Nova Pro and Lite take text, images, documents and video as input and generate text as output. Documents are not an input modality of the catalogue; the report counts them with images and video, so they are not listed separately. `audio` is not an input the report names for Nova Pro.
- `context-length` is 300000, the 300k tokens the report says Nova Pro supports (Section 2.3).
- The report gives no count of the model's size: no parameter count, no activated parameter count, no depth, width, feed-forward width, head counts, head dimension or vocabulary size, and no number of pretraining tokens. Every property of the entry that these would fill is left empty, and empty means that the source does not state it.
- The report calls the model based on the Transformer architecture and names neither its attention mechanism nor its normalization, activation function or positional encoding; `token-mixer`, `positional-encoding`, `normalization`, `activation` and `connection` are therefore left empty, although the model is a Transformer, as the [[Gemini 1.5 Pro]] entry records for the same reason. The report says nothing about whether the model is a mixture of experts, so the expert and routing properties are left empty.
- `data` records what the report says of the pretraining data of the family: a mixture of large amounts of multilingual and multimodal data from a variety of sources, including licensed data, proprietary data, open source datasets and publicly available data where appropriate, curated from over 200 languages (Section 1.1). The report gives no number of pretraining tokens, no optimizer, no learning-rate schedule, no batch size and no training precision, so those properties are left empty.
- `post-training` names [[Proximal policy optimization]]: the report says the models "learned from human preferences via methods like Direct Preference Optimization (DPO) and Proximal Policy Optimization (PPO)" (Section 1.1), and the wiki has an entry for PPO and for [[Direct preference optimization]]; the sentence says "methods like", so the two named methods are what the source states and no other. The catalogue has no entry for the supervised fine-tuning and the reward-model training that the same section names, as the [[Alpaca 7B]] entry records for the same reason. `reasoning-mode` is left empty: the report describes no reasoning mode. `distilled-from` is left empty: the report says developers can distill larger models to smaller ones through the Bedrock APIs, but does not say that Nova Pro was distilled from another model.
- The hub lists Nova Micro, Nova Lite, Nova Pro and Nova Premier as separate entries of the family; this entry records only Nova Pro.