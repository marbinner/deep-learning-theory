---
type: definition
kind: object
family: trained-model
summary: "Amazon's closed text-only model of December 2024, the fastest of the Nova family, with a 128,000-token context; its weights were not released."
axis: architecture
source: "[[amazonagi2025nova]]"
locator: "Abstract, Section 1.1, Section 2.3, Section 2.5, Table 1"
# Release
developer: Amazon
released: "2024-12-03"
open-weights: no
license:
modalities: [text]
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
context-length: 128000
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
data: "A mixture of large amounts of multilingual and multimodal data, trained on data from a variety of sources, including licensed data, proprietary data, open source datasets, and publicly available data where appropriate; curated from over 200 languages, with particular emphasis on Arabic, Dutch, English, French, German, Hebrew, Hindi, Italian, Japanese, Korean, Portuguese, Russian, Simplified Chinese, Spanish, and Turkish"
# Post-training
post-training: ["[[Reinforcement learning from human feedback]]", "[[Direct preference optimization]]", "[[Proximal policy optimization]]"]
reasoning-mode:
distilled-from:
review: draft
---

**Amazon Nova Micro** is Amazon's text-only model of the Amazon Nova family. The technical report that describes it says Nova Micro "is a text-only model that delivers our lowest-latency responses at very low cost" ([[amazonagi2025nova]], Abstract) and that Pro, Lite and Micro are based on the Transformer architecture, pretrained on a mixture of large amounts of multilingual and multimodal data curated from over 200 languages, and post-trained through stages that included supervised fine-tuning on instruction-demonstration pairs and reward-model training from human preference data, after which the models learned from human preferences via methods like [[Direct preference optimization|DPO]] and [[Proximal policy optimization|PPO]] (Section 1.1). Its context length is 128k tokens, the shortest of the three models the report names ([[amazonagi2025nova]], Section 2.3), and Amazon reports that it produces 210 output tokens per second, the fastest of the Nova family in the runtime measurements the report reproduces from Artificial Analysis (Table 1, Section 2.5). Amazon discloses no parameter count, no layer, width or head counts, no vocabulary size, no number of pretraining tokens, no optimizer, no schedule, no batch size, no precision and no licence for it, and the weights were not released.

```quote
Amazon Nova Pro, Lite, and Micro are based on the Transformer architecture [74]. Each model went through a series of training processes that began with pretraining using a mixture of large amounts of multilingual and multimodal data. Our models were trained on data from a variety of sources, including licensed data, proprietary data, open source datasets, and publicly available data where appropriate. We curated data from over 200 languages, with particular emphasis on Arabic, Dutch, English, French, German, Hebrew, Hindi, Italian, Japanese, Korean, Portuguese, Russian, Simplified Chinese, Spanish, and Turkish. After pretraining, models iteratively went through a series of fine-tuning stages, including Supervised Fine-Tuning (SFT) on instruction-demonstration pairs (including multimodal ones) and reward model (RM) training from human preference data [59]. Finally, the models learned from human preferences via methods like Direct Preference Optimization (DPO) [62] and Proximal Policy Optimization (PPO) [68] to ensure that the final models are aligned with human preferences in both quality and responsibility.
```

## Remarks

- The report states no parameter count, no layer, width, head or vocabulary counts, no number of pretraining tokens, no optimizer, no learning-rate schedule, no batch size and no precision for any Nova model, and the model has no published configuration file, so those properties are left empty; the properties of the catalogue that a developer has not disclosed are left out. The report names the Transformer architecture but not the attention mechanism of its layers, the feed-forward activation, the normalization or the positional encoding, so `token-mixer`, `activation`, `normalization` and `positional-encoding` are left empty too.
- The weights were not released and no licence is published, so `open-weights` is `no` and `license` is left empty. `released` is 3 December 2024, the day Amazon announced the Nova family and made Nova Micro generally available in Amazon Bedrock; the page of the technical report on Amazon Science says that the report "was originally published on December 3, 2024" ([the report's page](https://www.amazon.science/publications/the-amazon-nova-family-of-models-technical-report-and-model-card)), and Amazon's press release of the same day says the same, that Nova Micro, Lite and Pro "are generally available today" ([press release](https://press.aboutamazon.com/2024/12/introducing-amazon-nova-a-new-generation-of-foundation-models)). The AWS News Blog post of 03 DEC 2024 announces the family as available exclusively in Amazon Bedrock without the words "generally available" ([AWS News Blog](https://aws.amazon.com/blogs/aws/introducing-amazon-nova-frontier-intelligence-and-industry-leading-price-performance)). The report itself gives no release date, so this is the only date the entry takes from a source outside the report.
- `context-length` is the 128k the report gives for Micro (Section 2.3); the press release says the same, and says that over 2M input tokens were planned for early 2025 across the family, which this entry does not record.
- `post-training` names [[Reinforcement learning from human feedback]], [[Direct preference optimization]] and [[Proximal policy optimization]]. The report names the whole stage RLHF: Section 5.2 says that "we used both Supervised Fine Tuning (SFT) and Reinforcement Learning from Human Feedback (RLHF) methods to align our models" and that human preference data was "used as inputs to RLHF training where we also provided an RAI-specific reward model", which is the reward-model training of Section 1.1. The DPO and PPO of Section 1.1 are the examples it names within that stage, "via methods like Direct Preference Optimization (DPO) and Proximal Policy Optimization (PPO)", not a claim that they were the only methods used. Supervised fine-tuning on its own has no entry of the catalogue.
- `reasoning-mode` is left empty: the report says nothing about a reasoning mode. `distilled-from` is left empty: the report says that developers can run self-service distillation of larger models to smaller ones via the Bedrock APIs (Section 1.1), but not that Nova Micro itself was distilled from another model; the AWS News Blog says that Nova Pro serves as a teacher model to distill custom variants of Nova Micro and Lite, which describes customisation rather than how the released model was trained.
- The statements about training data, post-training and architecture are shared across Nova Pro, Lite and Micro and the report does not break them down per model; they are recorded here as the report states them for the family.
- The report gives the benchmark scores of Nova Micro and the runtime measurements of Section 2.5, which reproduce the Artificial Analysis figures of 29 November 2024 (Table 1, Section 2.5); no property of the catalogue records a benchmark score.