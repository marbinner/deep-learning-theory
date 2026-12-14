---
type: definition
kind: object
family: trained-model
summary: "SUTD StatNLP's 1.1-billion-parameter open-weight language model on the architecture and tokenizer of Llama 2 at small scale, pretrained on about three trillion tokens."
axis: architecture
source: "[[zhang2024tinyllama]]"
locator: "Abstract; Sections 2.1–2.5 and Table 1; the configuration file of the released checkpoint"
# Release
developer: "StatNLP Research Group, Singapore University of Technology and Design"
released: "2023-12"
open-weights: yes
license: Apache-2.0
modalities: text
config: https://huggingface.co/TinyLlama/TinyLlama-1.1B-intermediate-step-1431k-3T/raw/main/config.json
# Size
parameters: 1100048384
active-parameters:
layers: 22
width: 2048
ffn-width: 5632
head-dimension: 64
attention-heads: 32
key-value-heads: 4
vocabulary: 32000
context-length: 2048
tied-embeddings: no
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
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 3e12
optimizer: "[[AdamW]]"
schedule: "[[Cosine decay]]"
batch-size: "2M tokens"
precision:
multi-token-prediction:
data: "SlimPajama, with its GitHub subset removed, and code data sampled from the StarCoder training data, at a sampling ratio of about 7:3 natural language to code; about 950 billion distinct tokens, processed for approximately three epochs."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**TinyLlama** is a compact decoder-only Transformer language model of 1,100,048,384 parameters, pretrained by the StatNLP Research Group of the Singapore University of Technology and Design on a blend of natural-language and code data, and released with open weights under the Apache-2.0 licence. It is an experiment in training a small model on far more tokens than the [[Chinchilla]] scaling law prescribes: the report follows [[LLaMA]] and Llama 2 in building on their architecture and tokenizer and trains a 1.1B model on about 950 billion distinct tokens — SlimPajama with its GitHub subset removed, merged with code data from StarCoder at a ratio of about 7:3 — for approximately three epochs, cumulatively three trillion tokens; version 1.1 retrains from scratch after fixing scheduler and data-loading bugs and reduces the total to 2 trillion tokens, with a marginal gain, in a three-stage recipe of basic pretraining, continual pretraining on domain corpora and a cooldown that raises the batch size. Its 22 blocks of width 2,048 hold [[Grouped-query attention]] with 32 query heads and 4 key and value heads, each head of width 64, and [[SwiGLU]] feed-forward blocks of width 5,632; positions enter through [[RoPE]], each sublayer is preceded by [[RMSNorm]], the blocks are joined by [[Residual connection]]s, and the vocabulary holds 32,000 tokens with a context of 2,048. Pretraining runs with [[AdamW]] under a [[Cosine decay|cosine]] schedule from a peak of $4\times 10^{-4}$ to a floor of $4\times 10^{-5}$, 2,000 warmup steps, weight decay 0.1, gradient clipping 1.0 and batches of 2 million tokens. The report finds it outperforming OPT-1.3B and Pythia-1.4B on most commonsense reasoning tasks and scoring highest of the compared models on its problem-solving suite.

```quote
Specifically, we train a Transformer decoder-only model (Vaswani et al.,, 2017) with 1.1B parameters using up to 3 trillion tokens. [...] TinyLlama is then trained on these tokens across approximately three epochs, cumulatively processing 3 trillion tokens. [...] TinyLlama demonstrates remarkable performance in a series of downstream tasks. It significantly outperforms existing open-source language models with comparable sizes.
```

## Remarks

- The entry is the pretrained base model, the checkpoint `TinyLlama/TinyLlama-1.1B-intermediate-step-1431k-3T` that the report's Table 3 calls TinyLlama v1.0, whose branch name records the 3 trillion tokens. The configuration file of the released weights gives `num_hidden_layers` 22, `hidden_size` 2048, `intermediate_size` 5632, `num_attention_heads` 32, `num_key_value_heads` 4, `vocab_size` 32000, `max_position_embeddings` 2048, `tie_word_embeddings` false and `hidden_act` `silu`; these agree with Table 1 of the report, which gives the hidden size 2,048, the intermediate hidden size 5,632, the context length 2,048, 32 heads, 22 layers and a vocabulary of 32,000, and with Section 2.2, which states 32 query heads in 4 groups of key-value heads. The head dimension 64 is the width 2048 over the 32 query heads, which the configuration does not give separately.
- The parameter count is the exact total of the safetensors metadata of the released checkpoint, 1,100,048,384, which the entry takes over the report's rounded 1.1B. The count agrees with the configuration: a 32,000-by-2048 embedding and a separate 2048-by-32,000 output matrix ($2 \times 32{,}000 \times 2048 = 131{,}072{,}000$), 22 blocks of four attention projections of $2048 \times 2048$ and two key and value projections of $2048 \times 256$, three feed-forward projections of $2048 \times 5632$ and 22 RMSNorm weight vectors ($22 \times 51{,}399{,}936 = 1{,}130{,}798{,}592$), and one final RMSNorm of 2048.
- The report gives the architecture in prose and Table 1; the licence (Apache-2.0), the parameter count above and the release date come from the released checkpoint and its model card, and the GitHub repository dates the 3-trillion-token checkpoint 2023-12-28; `released` is that month. The model card of the base checkpoint records only that the training started on 2023-09-01, which is the project's start and not a release.
- The chat model `TinyLlama/TinyLlama-1.1B-Chat-v1.0` is a fine-tune of the base model: its model card says it follows Hugging Face's Zephyr training recipe, fine-tuned first on a variant of the UltraChat dataset and then aligned with direct preference optimization on UltraFeedback. The entry is the pretrained base model, so `post-training` is left empty; the catalogue has no entry for supervised fine-tuning that the property could take, and the chat variant is a separate release. `reasoning-mode` is left empty: no source describes a reasoning mode.
- The configuration names `silu` as the hidden activation, the gate of the gated linear unit that [[SwiGLU]] builds on, as the LLaMA and Alpaca entries record; Section 2.2 states that the model follows Llama 2 in adopting SwiGLU. Every layer has the same token mixer, so `layer-pattern` is empty. The report states pre-normalization with RMSNorm (Section 2.2), as `norm-placement: pre` records; the released implementation stores `input_layernorm` and `post_attention_layernorm` in every block, one before each sublayer. The report and the configuration name no normalization of the queries and keys, so `qk-norm` is left empty.
- The model is dense: it has no routed experts, so `experts`, `active-experts`, `shared-experts`, `routing`, `dense-layers` and `active-parameters` are left empty.
- The `data` property names the blend of v1.0 (Section 2.1) together with the corpora the continual-pretraining stage of v1.1 adds: the basic stage trains on SlimPajama alone, and the Math&Code and Chinese variants add StarCoder (its Python and Jupyter splits only), Proof Pile 2 and Skypile respectively (Section 2.5, Tables 6 and 7). The report gives no per-source shares of the total beyond the 7:3 ratio.
- The report does not state the training precision, whether more than the next token is predicted, or the post-training of the base checkpoint, so `precision`, `multi-token-prediction` and `post-training` are left empty. The `torch_dtype` of the base configuration, float32, is the format in which the checkpoint is stored and not a property of the training; the chat checkpoint stores bfloat16.
- The report's abstract says the model is pretrained "on around 1 trillion tokens for up to 3 epochs", with a footnote that v1.1 is trained for only 2 trillion; Sections 2.1 and 2.4 give the blend as about 950 billion tokens trained over approximately three epochs, cumulatively 3 trillion, and `training-tokens` records 3e12 for v1.0. The report evaluates v1.0, v1.1 and its two domain variants on commonsense reasoning, problem-solving and Chinese tasks against OPT-1.3B, Pythia-1.0B and Pythia-1.4B (Section 3), and reports that the Chinese variant keeps good English performance despite 50% Chinese data in its continual stage, which the authors offer as a hypothesis about the code data, not a finding.
