---
type: definition
kind: object
family: trained-model
summary: "OpenAI's autoregressive omni model, trained end-to-end across text, vision and audio in one network that takes and produces several modalities."
axis: architecture
source: "[[openai2024gpt4o]]"
locator: "Section 1"
# Release
developer: OpenAI
released:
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
context-length:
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
data: "The text and voice capabilities were pretrained on data up to October 2023: select publicly available data, mostly industry-standard machine learning datasets and web crawls, and proprietary data from data partnerships such as Shutterstock, with web data, code and math data, and images, audio and video among the key components."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**GPT-4o** is OpenAI's autoregressive omni model, which takes any combination of text, audio, image and video as input and generates any combination of text, audio and image outputs ([[openai2024gpt4o]], Section 1). It is trained end-to-end across text, vision and audio, so that all inputs and outputs are processed by the same neural network, and it responds to audio inputs in as little as 232 milliseconds, with an average of 320 milliseconds ([[openai2024gpt4o]], Section 1). OpenAI reports that it matches GPT-4 Turbo on text in English and on code, improves substantially on text in non-English languages, and is much faster and 50% cheaper in the API ([[openai2024gpt4o]], Section 1). Its text and voice capabilities were pretrained on data up to October 2023, from public web pages, code and math data, and images, audio and video, together with proprietary data from data partnerships, and its post-training aligns it to human preferences ([[openai2024gpt4o]], Section 2). OpenAI discloses no parameter count, no layer or width, no context length and no training-token count for it.

```quote
GPT-4o[1] is an autoregressive omni model, which accepts as input any combination of text, audio, image, and video and generates any combination of text, audio, and image outputs. It’s trained end-to-end across text, vision, and audio, meaning that all inputs and outputs are processed by the same neural network.
```

## Remarks

- The system card is a safety evaluation, not a technical report: it gives no parameter count, no layer, width or head count, no vocabulary size, no number for the context window and no number of pretraining tokens, and it names no optimizer, learning-rate schedule, batch size or number format. Those properties are left empty rather than filled from anything the card does not state.
- The card gives no release date for the model: it is dated 8 August 2024 and says that the model had already been deployed with text output, so `released` is left empty.
- The card says that post-training aligns the model to human preferences but does not name the algorithm, so `post-training` is left empty; the catalogue has an entry for reinforcement learning from human feedback, which the card does not name.
- `modalities` records what the model takes, as the card describes it: text, audio, image and video. The card says that all of them are processed by one network, and it does not give a context length.
- The card publishes no weights, no download and no licence, and describes the model as deployed, so `open-weights` is `no` and `license` is left empty.
- The card is also published at https://openai.com/index/gpt-4o-system-card/. Its arXiv record lists the corporate author OpenAI and several hundred contributors in one author list, with the colon of the paper's author line as an entry of its own; the paper note reproduces the record's list.
