---
type: definition
kind: object
family: trained-model
summary: "Meta's instruction-tuned 70-billion-parameter open-weight language model of December 2024, trained on 15 trillion tokens with grouped-query attention and a 128K-token context."
axis: architecture
source: "[[Llama 3.3 model card]]"
locator: "Model Information; Training Data"
# Release
developer: Meta
released: "2024-12-06"
open-weights: true
license: "Llama 3.3 Community License"
modalities: text
config: https://huggingface.co/meta-llama/Llama-3.3-70B-Instruct/raw/main/config.json
# Size
parameters: 7.0e10
active-parameters:
layers: 80
width: 8192
ffn-width: 28672
head-dimension: 128
attention-heads: 64
key-value-heads: 8
vocabulary: 128256
context-length: 131072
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
norm-placement:
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 1.5e13
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "A new mix of publicly available online data, with a knowledge cutoff of December 2023."
# Post-training
post-training: "[[Reinforcement learning from human feedback]]"
reasoning-mode:
distilled-from:
review: draft
---

**Llama 3.3 70B** is Meta's instruction-tuned, open-weight autoregressive Transformer language model of 70 billion parameters, released on 6 December 2024 under the Llama 3.3 Community License. It is a dense model of 80 blocks of width 8,192; every block has [[Grouped-query attention]] with 64 query heads and 8 key and value heads of dimension 128, a feed-forward block of width 28,672 under the [[SwiGLU]] activation, [[RMSNorm]] normalization and a [[Residual connection]], and positions are encoded by [[RoPE]] with a base frequency of 500,000. Its tokenizer has 128,256 tokens and it is made for contexts of up to 131,072 tokens. It was pretrained on about 15 trillion tokens of a new mix of publicly available online data with a knowledge cutoff of December 2023, then post-trained by supervised fine-tuning and [[Reinforcement learning from human feedback]]; the card presents it as a multilingual dialogue model for eight languages.

```quote
The Meta Llama 3.3 multilingual large language model (LLM) is an instruction tuned generative model in 70B (text in/text out). The Llama 3.3 instruction tuned text only model is optimized for multilingual dialogue use cases and outperforms many of the available open source and closed chat models on common industry benchmarks. [...] Llama 3.3 is an auto-regressive language model that uses an optimized transformer architecture. The tuned versions use supervised fine-tuning (SFT) and reinforcement learning with human feedback (RLHF) to align with human preferences for helpfulness and safety.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights. The official `config.json` of `meta-llama/Llama-3.3-70B-Instruct` is behind the licence gate, so the values were read from ungated copies of the same file in `unsloth/Llama-3.3-70B-Instruct`, `RedHatAI/Llama-3.3-70B-Instruct-FP8-dynamic`, `RedHatAI/Llama-3.3-70B-Instruct-quantized.w8a8`, `neuralmagic/Llama-3.3-70B-Instruct-quantized.w8a8` and `casperhansen/llama-3.3-70b-instruct-awq`, which agree on every architectural key; the `config` property gives the address of the official file. The keys `hidden_size`, `intermediate_size`, `num_hidden_layers`, `num_attention_heads`, `num_key_value_heads`, `head_dim`, `vocab_size`, `max_position_embeddings`, `rope_theta` and `tie_word_embeddings` give the width, the feed-forward width, the depth, the query heads, the key and value heads, the head dimension, the vocabulary, the context, the rotary base and the untied embeddings.
- The model card's model tree names `meta-llama/Llama-3.1-70B` as the base model of this release, and the architecture of the released weights has the numbers that Table 3 of [[grattafiori2024llama]] gives for the 70B model of Llama 3.1: 80 layers, a width of 8,192, a feed-forward width of 28,672, 64 attention heads and 8 key and value heads. The report describes the Llama 3 architecture as a standard dense Transformer with grouped-query attention, [[SwiGLU]] and [[RoPE]]; the configuration confirms the activation as `silu` and the rotary base as 500,000.
- The configuration gives a vocabulary of 128,256 tokens, while Table 3 of the report gives 128,000 for the Llama 3.1 70B model; the entry gives the configuration's number, which describes the released weights. The configuration gives a context of 131,072 tokens, which the card rounds to 128k.
- The card gives the parameter count only as 70B, so the entry gives 7.0e10 and does not take the larger count of the stored tensors from the file listing. The model is dense: the configuration has no mixture-of-experts keys, so every parameter acts on every token, and the entry leaves `active-parameters` to the 70 billion of `parameters` rather than repeat it and leaves the expert properties empty.
- The report does not state where the normalization stands relative to each block, and neither the card nor the configuration does, so `norm-placement` is left empty. The configuration records only the RMSNorm epsilon, and no query-key normalization, so `qk-norm` is left empty.
- The card gives no optimizer, learning-rate schedule, batch size or training precision for pretraining, so those properties are left empty. It does not state whether the model predicts more than the next token, so `multi-token-prediction` is left empty.
- The post-training property names only the method that has an entry of the catalogue. The card also names supervised fine-tuning, which is described in the paragraph above but has no entry of the `rl-algorithm` or `loss` families to link. The card names reinforcement learning with human feedback without naming the reinforcement-learning algorithm.
- The card states no reasoning mode before an answer, so `reasoning-mode` is left empty, and it names no model from which this one was distilled, so `distilled-from` is left empty.
- The eight supported languages of the card are English, German, French, Italian, Portuguese, Hindi, Spanish and Thai; the card says the model was trained on a broader collection of languages than these.
