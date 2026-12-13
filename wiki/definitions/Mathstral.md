---
type: definition
kind: object
family: trained-model
summary: "Mistral AI's open-weight 7-billion-parameter model for mathematical and scientific tasks of July 2024, built on Mistral 7B, with a 32,768-token vocabulary, rotary embeddings of base 1,000,000 and no sliding window."
aliases: ["Mathstral 7B", "Mathstral-7B-v0.1"]
axis: architecture
source: "[[mathstralblog]]"
locator: "The announcement of 16 July 2024 and the model card of the released weights; the configuration file of the released weights"
# Release
developer: Mistral AI
released: "2024-07-16"
open-weights: true
license: Apache 2.0
modalities: [text]
config: https://huggingface.co/mistralai/Mathstral-7B-v0.1/raw/main/config.json
# Size
parameters: 7248023552
active-parameters:
layers: 32
width: 4096
ffn-width: 14336
head-dimension: 128
attention-heads: 32
key-value-heads: 8
vocabulary: 32768
context-length: 32768
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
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
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Mathstral** is Mistral AI's open-weight language model of July 2024 that specializes in mathematical and scientific tasks: the announcement says that it stands on the shoulders of [[Mistral 7B]], that it is an instructed model, and that it was produced in the context of Mistral AI's collaboration with Project Numina, achieving 56.6% on MATH and 63.47% on MMLU. The configuration of the released weights gives its architecture: 32 blocks of width 4096 with [[RMSNorm]] before each of their two sublayers, [[Grouped-query attention]] with 32 query heads and 8 key and value heads of dimension 128, [[RoPE|rotary position embeddings]] with a base frequency of 1,000,000 and no sliding window, a gated feed-forward block of width 14,336 whose activation is [[SwiGLU]], and untied input and output embeddings over a vocabulary of 32,768 tokens at a context of 32,768 tokens. Of the keys of the configuration, three differ from the configuration of [[Mistral 7B]] in what the architecture is: the vocabulary is larger, the base frequency of the rotary embeddings is a hundred times larger, and the sliding window of [[Mistral 7B]] is absent; the remaining keys differ only in the saved precision of the weights and in the versions the two configurations were saved with.

```quote
We're contributing Mathstral to the science community to bolster efforts in advanced mathematical problems requiring complex, multi-step logical reasoning. The Mathstral release is part of our broader effort to support academic projects—it was produced in the context of our collaboration with [Project Numina](https://projectnumina.ai/). [...] Akin to Isaac Newton in his time, Mathstral stands on the shoulders of Mistral 7B and specializes in STEM subjects. It achieves state-of-the-art reasoning capacities in its size category across various industry-standard benchmarks. In particular, it achieves 56.6% on MATH and 63.47% on MMLU. [...] Mathstral is an instructed model – use it or fine-tune it as such, referring to our documentation. Weights are hosted on [HuggingFace](https://huggingface.co/mistralai/mathstral-7B-v0.1).
```

## Remarks

- No technical report of Mathstral is on arXiv; the [[mathstralblog|announcement]] of 16 July 2024, the [[mathstralcard|model card]] of the released weights and the configuration file of the released weights are the sources. The numbers of the architecture are those of the configuration, which describes the released weights; `params.json` of the same repository agrees with it on every field, including the vocabulary of 32,768 and the `rope_theta` of 1,000,000. The announcement gives no architectural number beyond its 7B size and its 32k context window, which the configuration confirms: `max_position_embeddings` is 32,768, and the parameter count of the weights rounds to 7B.
- The parameter count 7,248,023,552 is the one that Hugging Face reports for the safetensors of the repository; the card gives it only as 7B.
- The release date is that of the announcement, dated July 16, 2024; the repository of the weights was created on the same day. The licence is the Apache 2.0 that the card states and that the announcement's introductory paragraph gives for the weights, a paragraph every Wayback capture of the page from its first on 16 July 2024 to that of 13 June 2026 carries, and that the page as it stands now does not carry.
- The 32 query heads and 8 key and value heads make the attention [[Grouped-query attention]], in which four query heads share each key and value head. The head dimension 128 is what `params.json` gives; the configuration has no key for it, and its width of 4096 over 32 query heads gives the same number. The configuration sets `sliding_window` to null, so the model attends over the whole context and, unlike [[Mistral 7B]], `token-mixer` names only the grouped-query attention. The context length is the configuration's `max_position_embeddings` of 32,768.
- The index of the weights names `input_layernorm` and `post_attention_layernorm` in every layer and `model.norm` at the end, which places [[RMSNorm]] before each of the two sublayers, and `norm-placement` is `pre`. The index names the three projections `gate_proj`, `up_proj` and `down_proj` of a gated feed-forward block, and the configuration's `hidden_act` of `silu` is the activation of the gate; the entry names the gated unit, [[SwiGLU]], as the [[Mistral NeMo 12B]] entry does for the same block. No source states where the residual connections stand, so `connection` is empty. No source states a normalization of queries or keys, so `qk-norm` is empty.
- The model has one dense feed-forward block per layer and no mixture of experts, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are empty, and `active-parameters` is empty rather than repeat `parameters`.
- No source states the number of training tokens, the optimizer, the learning-rate schedule, the batch size, the training precision, whether the model is trained to predict more than the next token, or the pretraining data, so those properties are empty. The card's `torch_dtype` of `float32` is the format of the released weights, not of training, so `precision` is empty too.
- The announcement says that the model stands on the shoulders of Mistral 7B and is an instructed model, but it states no recipe of how the instruction tuning was done, and no source names a supervised fine-tuning or reinforcement-learning entry among the post-training methods; `post-training` is therefore empty. `distilled-from` is empty: no source names a model whose outputs it was trained on. `reasoning-mode` is empty: no source says whether the model reasons at length before it answers.
- The quotation keeps the Markdown link of the announcement's text as it is written on the page.