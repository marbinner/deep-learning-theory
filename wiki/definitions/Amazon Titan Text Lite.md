---
type: definition
kind: object
family: trained-model
summary: "Amazon's light weight closed text model of November 2023, with a 4,000-token context, for fine-tuning and cost-effective English-language tasks."
axis: architecture
source: "[[Titan Text Service Card]]"
locator: "Overview; Intended use cases and limitations; Design, Controllability"
# Release
developer: Amazon
released: "2023-11-29"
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
context-length: 4000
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
data: "Curated data from a variety of sources, including licensed and proprietary data, open source datasets, and publicly available data where appropriate."
# Post-training
post-training: "[[Reinforcement learning from human feedback]]"
reasoning-mode:
distilled-from:
review: draft
---

**Amazon Titan Text Lite** is the compact model of Amazon Titan Text, the family of proprietary large language models that the AWS AI Service Card of 29 November 2023 describes as designed for enterprise use cases, each generating a text completion in response to a text prompt ([[Titan Text Service Card]], Overview). The card calls it a light weight efficient model ideal for fine-tuning for English-language tasks, including summarization and copywriting, where customers want a more cost-effective model that is also highly customizable; the Overview adds that it is compact enough to be fine-tuned and operated at a lower cost than Titan Text Express, which is more capable with a higher cost per inference. Its context length is up to 4,000 tokens. The family performs token inference with transformer-based generative machine learning: given a prompt it predicts the next most likely token, appends it and iterates until a stopping condition is met. The card says Amazon pre-trained the models on curated data from a variety of sources, including licensed and proprietary data, open source datasets and publicly available data where appropriate, and adjusted their weights via supervised fine tuning and reinforcement learning with human feedback to increase the alignment between the Titan Text LLMs and its design goals.

```quote
Amazon Titan Text is a family of proprietary large language models (LLMs) designed for enterprise use cases. [...] Titan Text Lite is compact enough to be fine-tuned and operated at a lower cost, while Titan Text Express is more capable but with higher cost per inference. [...] Amazon Titan Text Lite is a light weight efficient model ideal for fine-tuning for English-language tasks, including summarization and copywriting, where customers want a more cost-effective model that is also highly customizable. It has a context length of up to 4,000 tokens. [...] Titan Text LLMs perform token inference using transformer-based generative machine learning. [...] 1/ we pre-train the LLM using curated data from a variety of sources, including licensed and proprietary data, open source datasets, and publicly available data where appropriate; 2/ we adjust model weights via supervised fine tuning (SFT) and reinforcement learning with human feedback (RLHF) to increase the alignment between Titan Text LLMs and our design goals
```

## Remarks

- The model is closed: the service card calls Amazon Titan Text a family of proprietary large language models, so `open-weights` is `no` and no licence is published, and `license` and `config` are left empty. The card never says the weights are not published; the property records the inference from "proprietary" and from the model being a managed subservice of Amazon Bedrock used through the Console and the Bedrock API. The card applies to the release of Titan Text Lite and Titan Text Express current as of 29 November 2023, and the launch post of that date announces both models as now generally available in Amazon Bedrock ([[Titan Text launch post]], opening paragraph), so `released` is "2023-11-29". The model is a text model: each LLM generates a text completion in response to a text prompt, so `modalities` is `[text]`.
- `context-length` is 4,000: the card gives the context length of Titan Text Lite as up to 4,000 tokens, in the paragraph that describes it.
- The card gives no parameter count, no number of layers, width, feed-forward width, head counts, vocabulary size or number of pretraining tokens, no optimizer, schedule, batch size or precision, and no statement about tied embeddings, so those properties are left empty and empty means the source does not state it. The card says the models are "transformer-based" but names no token mixer, positional encoding, normalization, connection or activation, and no property of a family entry is filled from a source that does not name it.
- `data` records what the card says of the pretraining data: curated data from a variety of sources, including licensed and proprietary data, open source datasets, and publicly available data where appropriate. The card gives no token count for it.
- `post-training` names [[Reinforcement learning from human feedback]]: the card says the model weights are adjusted via supervised fine tuning (SFT) and reinforcement learning with human feedback (RLHF). The `post-training` property takes only entries of the families `rl-algorithm` or `loss`, and supervised fine tuning is an entry of neither family — its page [[Fine-tuning (definition)]] is a procedure on the algorithm axis, and no entry of either family names it — so that stage is described here and not linked, as the Flan-T5, GPT-1 and BitNet b1.58 2B4T entries record for the same reason. The card names no reasoning mode and distils the model from no other model, so `reasoning-mode` and `distilled-from` are left empty.
- The card's evaluations report Titan Text Lite next to Titan Text Express — on an automated harmlessness test it generates 0.41% harmful responses and incorrectly declines 21.00% of control prompts, on CivilComments 60% accuracy against 68%, on BBQ 47% accuracy with a bias score of 3% on ambiguous prompts, on BoolQ 78% accuracy, and on robustness 0.63 in the open-book setting on NaturalQuestions and 0.96 on IMDB Review — but these are AWS's own test results, not properties of the model, and are not recorded in the family's properties.
