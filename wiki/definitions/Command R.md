---
type: definition
kind: object
family: trained-model
summary: "Cohere's open-weights 35-billion-parameter language model of March 2024, a decoder-only transformer trained for retrieval-augmented generation with citations and for single- and multi-step tool use."
axis: architecture
source: "[[c4ai-command-r-v01 model card]]"
locator: "Model Summary; Model Details; the configuration of the released weights; the `transformers` implementation of the Cohere architecture"
# Release
developer: "Cohere and Cohere Labs"
released: "2024-03-11"
open-weights: yes
license: "CC-BY-NC 4.0 with an acceptable use addendum"
modalities: [text]
config: https://huggingface.co/CohereLabs/c4ai-command-r-v01/raw/main/config.json
# Size
parameters: 34980831232
active-parameters:
layers: 40
width: 8192
ffn-width: 22528
head-dimension: 128
attention-heads: 64
key-value-heads: 64
vocabulary: 256000
context-length: 131072
tied-embeddings: yes
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm: no
# Feed-forward
activation: "[[SwiGLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[Layer normalization (definition)]]"
norm-placement: pre
connection: "[[Parallel attention and feed-forward]]"
# Pretraining
training-tokens:
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "The model is optimised for English, French, Spanish, Italian, German, Brazilian Portuguese, Japanese, Korean, Simplified Chinese and Arabic, and the pre-training data additionally included Russian, Polish, Turkish, Vietnamese, Dutch, Czech, Indonesian, Ukrainian, Romanian, Greek, Hindi, Hebrew and Persian (Model Details)."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Command R** is Cohere's open-weights 35-billion-parameter decoder-only transformer language model of March 2024, a research release optimised for reasoning, summarisation and question answering, with retrieval-augmented generation and tool use. Its released weights hold 34,980,831,232 parameters in 40 blocks of width 8192: each block applies [[Multi-head attention]] with 64 query heads and 64 key and value heads of dimension 128, and a feed-forward block of width 22528 with the [[SwiGLU]] gate, to the same input normalised by [[Layer normalization (definition)]], and adds both outputs to it with a [[Parallel attention and feed-forward]] connection; positions enter through [[RoPE]] with a base of 8,000,000, and the input and output embeddings are shared over a vocabulary of 256,000 tokens. The context extends to 131,072 tokens, which the model card gives as 128K. The model is developed by Cohere and Cohere Labs and released under a CC-BY-NC licence with an acceptable use addendum. After pre-training it is aligned by supervised fine-tuning and preference training, and it is trained for grounded generation with citations to supplied document snippets and for single-step and multi-step tool use.

```quote
Cohere Labs Command-R is a research release of a 35 billion parameter highly performant generative model. Command-R is a large language model with open weights optimized for a variety of use cases including reasoning, summarization, and question answering. Command-R has the capability for multilingual generation evaluated in 10 languages and highly performant RAG capabilities. [...] Model Architecture: This is an auto-regressive language model that uses an optimized transformer architecture. After pretraining, this model uses supervised fine-tuning (SFT) and preference training to align model behavior to human preferences for helpfulness and safety.
```

## Remarks

- The parameter count is the exact total of the released safetensors files, read from the Hugging Face API for `CohereLabs/c4ai-command-r-v01` (34,980,831,232 in F16); the model card gives 35 billion parameters and the repository displays 35B. The repository is gated: its `config.json` and its weights need an accepted licence agreement, and `config` gives the official file, which could not be read. The architectural numbers come from public copies of the configuration made from the released weights, in particular `andrewcanis/c4ai-command-r-v01-8bit`, whose configuration names `CohereForAI/c4ai-command-r-v01` as its source, and `Aratako/c4ai-command-r-v01-japanese-instruct`: 40 layers, a hidden size of 8192, an intermediate size of 22528, 64 attention heads, 64 key and value heads, a vocabulary of 256000, `tie_word_embeddings` true, `hidden_act` silu, `rope_theta` 8000000, `attention_bias` false and `layer_norm_eps` 1e-5.
- The head dimension is 128: the configuration's width of 8192 over its 64 query heads. The model card gives the context length as 128K; the configuration's `model_max_length` is 131072, while its `max_position_embeddings` is 8192, the position table of the released configurations rather than the context the model is made for.
- The token mixer, the positional encoding, the activation, the normalization and the connection are not named by the model card, which says only that the model "uses an optimized transformer architecture". They are read from the configuration and from the `transformers` implementation of the `cohere` architecture: the configuration sets 64 key and value heads for 64 query heads, so the attention is [[Multi-head attention]] without grouping, and `rope_theta` 8000000; the implementation multiplies the SiLU of a gate projection by an up projection before a down projection, which is [[SwiGLU]]; each block normalizes its input once, applies the attention and the feed-forward block to that one normalized state and adds their outputs to the input, which is the [[Parallel attention and feed-forward]] block of [[Layer normalization (definition)]] with no learned shift; and the configuration has no `use_qk_norm` key, so `qk-norm` is no, unlike the later [[Command R Plus]].
- The model card names no post-training algorithm of the catalogue: it says that the model was aligned by supervised fine-tuning and preference training, and that grounded generation, single-step tool use and multi-step tool use were trained in by a mixture of supervised fine-tuning and preference fine-tuning, but it names no algorithm, so `post-training` is empty.
- No source states the number of pre-training tokens, the optimizer, the schedule, the batch size, the training precision or the multi-token-prediction objective, so those properties are empty. The card lists the 10 languages the model is optimised for and the 13 further languages of its pre-training data, and `data` records both as the card states them.
- The release date is the creation date of the Hugging Face repository, 11 March 2024, in the repository's record at `https://huggingface.co/api/models/CohereLabs/c4ai-command-r-v01`, which the card does not repeat; the card gives the licence, the text modalities and the 128K context. No technical report of the model is named by the card, and a search of arXiv for the model's name and developer found none, so the card and the configuration are its sources.
- The model is dense: every parameter acts on every token. The expert and routing properties are left empty because there is no mixture-of-experts layer, and `dense-layers` because no source counts dense layers in place of experts.
