---
type: definition
kind: object
family: trained-model
summary: "Amazon's low-cost multimodal model of December 2024, whose weights were not released: it takes text, images, documents and video as input and generates text, over a 300,000-token context."
axis: architecture
source: "[[amazonagi2024nova]]"
locator: "Abstract; Section 1.1; Section 2.3"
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
data: "A mixture of large amounts of multilingual and multimodal data from licensed data, proprietary data, open source datasets, and publicly available data, curated from over 200 languages."
# Post-training
post-training: ["[[Direct preference optimization]]", "[[Proximal policy optimization]]", "[[Reinforcement learning from human feedback]]"]
reasoning-mode:
distilled-from:
review: draft
---

**Amazon Nova Lite** is the low-cost multimodal model of the Amazon Nova family, which Amazon announced on 3 December 2024 and made available through the Amazon Bedrock API ([[amazonagi2024nova]]). It takes text, images, documents and video as input and generates text as output, and the report calls it lightning fast for processing images, video, documents and text, one of the fastest models in its intelligence tier; Artificial Analysis, which the report cites, measured it generating 157 output tokens per second on inputs of 1,000 tokens and outputs of 100 tokens (Abstract; Sections 1.1 and 2.5). It supports a context length of 300,000 tokens (Section 2.3). What is particular about it, as the report states, is its post-training: after pretraining on a mixture of large amounts of multilingual and multimodal data from licensed, proprietary, open source and publicly available sources curated from over 200 languages, the models of the family iteratively went through supervised fine-tuning on instruction-demonstration pairs, including multimodal ones, and reward-model training from human preference data, and then learned from human preferences by [[Direct preference optimization]] and [[Proximal policy optimization]], the report presenting these as reinforcement learning from human feedback (Section 1.1). The report states that Nova Pro and Lite are based on the [[Transformers|Transformer]] architecture and gives no numbers of the architecture, and that developers can fine-tune Lite with multimodal or text data through the Bedrock APIs (Section 1.1).

```quote
Amazon Nova Lite is a low-cost multimodal model that is lightning fast for processing images, video, documents and text. [...] Our multimodal models, Amazon Nova Pro and Lite, take text, images, documents, and video as input and generate text as output. [...] Amazon Nova Pro, Lite, and Micro are based on the Transformer architecture. [...] Finally, the models learned from human preferences via methods like Direct Preference Optimization (DPO) [62] and Proximal Policy Optimization (PPO) [68] to ensure that the final models are aligned with human preferences in both quality and responsibility.
```

## Remarks

- The report is the source of this entry and states no property of Nova Lite beyond what the entry fills in. It gives no parameter count, no layer, width, head or vocabulary numbers, no token counts, no optimizer, no schedule, no batch size and no precision, so those properties are left empty; the properties of the catalogue that a developer has not disclosed are left out.
- The weights were not released: the report says the models are served through the Amazon Bedrock API and publishes no weights or licence, so `open-weights` is `no` and `license` and `config` are left empty.
- The report was published on 3 December 2024, the date its page on Amazon Science gives, and the AWS service card of the family is dated the same day, so `released` is `2024-12`.
- The report says Nova Pro and Lite take text, images, documents and video as input and generate text as output (Section 1.1), so `modalities` carries text, image and video; documents enter as images, which the report's document-understanding evaluation confirms (DocVQA, Section 2.1.2). The report gives the context length of Nova Lite as 300k tokens (Section 2.3), so `context-length` is 300000.
- The report describes the post-training of the family as supervised fine-tuning on instruction-demonstration pairs, reward-model training from human preference data, and then learning from human preferences by DPO and PPO (Section 1.1). The catalogue has no entry for supervised fine-tuning, and the reward-model training is the [[Reinforcement learning from human feedback]] procedure of the catalogue, whose methods include PPO and DPO; `post-training` names the three entries the report's description covers.
- The report says nothing about a reasoning mode, so `reasoning-mode` is left empty. It says developers can run custom fine-tuning and distillation of larger models to smaller ones through the Bedrock APIs (Section 1.1), but names no model Nova Lite was distilled from, so `distilled-from` is left empty.
- The runtime numbers of Section 2.5 are measurements of the hosted API by Artificial Analysis on 29 November 2024, not properties of the architecture, and the entry names them in the body rather than in a property of the family.
- The quote was compared with the text that arXiv renders of 2506.12103 by `dlt verify`, which found every word of it, the citation numbers [62] and [68] included; the paper note gives that identifier and lists every author the arXiv record names, "Amazon AGI" first, in its order.
- No page of the wiki discusses this model yet, so the entry is linked from the hub [[Language models]] only.