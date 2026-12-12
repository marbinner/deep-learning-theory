---
type: definition
kind: object
family: trained-model
summary: "OpenAI's closed GPT-3.5 chat model of March 2023, the model behind ChatGPT, with a 16,385-token context in its final snapshot."
axis: architecture
source: "[[GPT-3.5 Turbo model card]]"
locator: "GPT-3.5 Turbo"
# Release
developer: OpenAI
released: "2023-03"
open-weights: no
license:
modalities: text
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
context-length: 16385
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
data:
# Post-training
post-training: ["[[Reinforcement learning from human feedback]]", "[[Proximal policy optimization]]"]
reasoning-mode:
distilled-from:
review: draft
---

**GPT-3.5 Turbo** is OpenAI's closed chat model of the GPT-3.5 series, released in the API in March 2023. OpenAI describes it as the same model used in the ChatGPT product ([[Introducing APIs for GPT-3.5 Turbo and Whisper]]), and later says that `gpt-3.5-turbo` powers ChatGPT for millions of users ([[Function calling and other API updates]]). It takes text and returns text, was optimized for chat through the Chat Completions API and works for non-chat tasks as well; the final default snapshot, `gpt-3.5-turbo-0125`, has a context window of 16,385 tokens, a maximum of 4,096 output tokens and a knowledge cutoff of 1 September 2021 ([[GPT-3.5 Turbo model card]]). The standard version had a 4k context, and OpenAI added a 16k-context version in June 2023 ([[Function calling and other API updates]]). OpenAI says that `gpt-3.5-turbo`, as released in March 2023, is the same model used in ChatGPT ([[Introducing APIs for GPT-3.5 Turbo and Whisper]]), and that ChatGPT was fine-tuned from a model in the GPT-3.5 series, first with supervised fine-tuning on conversations written by human trainers and then with reinforcement learning from human feedback and proximal policy optimization ([[Introducing ChatGPT]]). None of the sources cited here gives a parameter count, a layer or width, a vocabulary, a training-token count, an optimizer, schedule, batch size or number format, or weights or a licence, and those properties are left empty.

```quote
GPT-3.5 Turbo models can understand and generate natural language or code and have been optimized for chat using the Chat Completions API but work well for non-chat tasks as well.
```

## Remarks

- The model card is the page as it stood after the model was shut down on 23 October 2026; it is the source of the context window, the output limit, the knowledge cutoff, the default snapshot and the text modalities ([[GPT-3.5 Turbo model card]], Model details).
- `released` is the month of the API announcement that introduced `gpt-3.5-turbo` ([[Introducing APIs for GPT-3.5 Turbo and Whisper]]). The announcement does not print its own date; the June 2023 update says that the model was released earlier that year and dates the data privacy and security guarantees that accompanied it to 1 March ([[Function calling and other API updates]]).
- The standard version had a 4k context, and OpenAI added a 16k-context version in June 2023 ([[Function calling and other API updates]]). The final default snapshot has a context window of 16,385 tokens ([[GPT-3.5 Turbo model card]], Model details).
- `post-training` is recorded for the March 2023 `gpt-3.5-turbo`, which OpenAI identifies with ChatGPT: reinforcement learning from human feedback and proximal policy optimization ([[Introducing APIs for GPT-3.5 Turbo and Whisper]]; [[Introducing ChatGPT]]). The sources do not state the post-training of later snapshots, and the model card names no post-training method. The catalogue has no entry for supervised fine-tuning, which the ChatGPT page also names, so `post-training` does not name it.
- `modalities` is text, as the model card gives both the input and the output modalities as text; code is generated as text ([[GPT-3.5 Turbo model card]], Model details).
- `open-weights` is `no`: the model card publishes no weights, no licence for them and no configuration file, and the model was available only through OpenAI's API ([[GPT-3.5 Turbo model card]]).
- No source cited here states a parameter count, a layer, width, feed-forward width, head dimension or head count, a vocabulary size, a training-token count, an optimizer, a learning-rate schedule, a batch size, a number format, the pretraining data or whether the model predicts more than the next token. Those properties are left empty rather than guessed.
- No source cited here names the token mixer, the normalization, the activation, the positional encoding or the connection of the model's blocks. The wiki has entries for these design choices, but the entry names none of them, because the model card and the announcements do not say which ones GPT-3.5 Turbo uses.
