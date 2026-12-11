---
type: definition
kind: object
family: trained-model
summary: "Anthropic's general-purpose language model of July 2023, a transformer trained by unsupervised learning, RLHF and Constitutional AI, with a 100K-token input."
axis: architecture
source: "[[Claude 2 Model Card]]"
locator: "Section 2, Model details"
# Release
developer: Anthropic
released: "2023-07"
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
context-length: 100000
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
data: "A proprietary mix of publicly available information from the internet, datasets licensed from third-party businesses, and data that users affirmatively share or that crowd workers provide; the training data cuts off in early 2023, with roughly 10 percent of it non-English"
# Post-training
post-training: "[[Reinforcement learning from human feedback]]"
reasoning-mode:
distilled-from:
review: draft
---

**Claude 2** is a general-purpose large language model from Anthropic, released in July 2023 and announced on 11 July 2023 together with a public-facing beta website and an API for businesses offered for the same price as Claude 1.3 ([[Claude 2 announcement]], [[Claude 2 Model Card]]). The model card says that Claude 2 and the earlier Claude models use a transformer architecture and are trained via unsupervised learning, reinforcement learning from human feedback, and Constitutional AI, with both a supervised and a reinforcement learning phase ([[Claude 2 Model Card]]). Its training data is a proprietary mix of publicly available information from the internet, datasets licensed from third-party businesses, and data that users affirmatively share or that crowd workers provide, cutting off in early 2023 with roughly 10 percent of it non-English ([[Claude 2 Model Card]]). The announcement says users can input up to 100K tokens in each prompt, so `context-length` is the 100K the model supports at launch, while the card says the model was trained with a context window of 200K tokens, roughly 150,000 words ([[Claude 2 announcement]], [[Claude 2 Model Card]]). Anthropic reports that Claude 2 scored 76.5% on the multiple choice section of the Bar exam, 71.2% on Codex HumanEval and 88.0% on GSM8k, against 73.0%, 56.0% and 85.2% for Claude 1.3, and that on an internal red-teaming evaluation it was 2x better at giving harmless responses compared to Claude 1.3 ([[Claude 2 announcement]]).

```quote
Both Claude 2 and previous Claude models are general purpose large language models. They use a transformer architecture and are trained via unsupervised learning, RLHF, and Constitutional AI (including both a supervised and Reinforcement Learning (RL) phase). Claude 2 was developed by Anthropic and released in July 2023.
```

## Remarks

- The model card and the announcement state no parameter count, layer or head counts, vocabulary size, number of pretraining tokens, optimizer, schedule, batch size or precision, and the model has no published configuration file, so those properties are left empty. The card names the transformer architecture but not the attention mechanism of its layers, so `token-mixer` is left empty too.
- The announcement and the model card do not publish the weights or a licence, so `open-weights` is `no` and `license` is left empty. The card says the model was released in July 2023 and the announcement page carries the date 11 July 2023, so `released` is the month.
- The card says Claude 2 was trained with a context window of 200K tokens while 100K tokens are supported at launch, and the announcement says users can input up to 100K tokens in each prompt, so `context-length` is 100000, the context the model offers.
- The card says the models are trained via unsupervised learning, RLHF and Constitutional AI. The wiki has an entry for reinforcement learning from human feedback but none for Constitutional AI, so `post-training` names only the former; the card does not say that the human feedback trained a reward model, and the announcement says nothing about the post-training.
- The card says Claude models answer questions using data from before early 2023 and do not search the web. Neither source names a modality: the card calls Claude 2 and the earlier Claude models "general purpose large language models", and the announcement describes users inputting tokens in each prompt and Claude writing documents, memos, letters and stories, so the only modality either source describes is text, and `modalities` is `[text]`. The card says nothing about a reasoning mode, so `reasoning-mode` is left empty.