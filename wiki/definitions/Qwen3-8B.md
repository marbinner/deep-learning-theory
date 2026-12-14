---
type: definition
kind: object
family: trained-model
summary: "The Qwen team's open-weight dense language model of April 2025, which answers in a thinking mode or a non-thinking mode and whose post-training is distillation from larger models."
axis: architecture
source: "[[yang2025qwen3]]"
locator: "Section 2, Table 1; Section 4.5"
# Release
developer: "Alibaba's Qwen team"
released: "2025-04"
open-weights: true
license: Apache 2.0
modalities: text
config: https://huggingface.co/Qwen/Qwen3-8B/raw/main/config.json
# Size
parameters: 8190735360
active-parameters:
layers: 36
width: 4096
ffn-width: 12288
head-dimension: 128
attention-heads: 32
key-value-heads: 8
vocabulary: 151936
context-length: 40960
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm: true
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
training-tokens:
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "A corpus of 36 trillion tokens in 119 languages and dialects, with coding, STEM, reasoning, books, multilingual text and synthetic data, and text read from PDF documents; the same corpus is given to every model of the Qwen3 series."
# Post-training
post-training:
reasoning-mode: switchable
distilled-from:
review: draft
---

**Qwen3-8B** is an open-weight dense causal language model of the Qwen team, one of the six dense models of the Qwen3 series and one of the lightweight models whose post-training the report designs as distillation from larger models. Its 36 blocks are of width 4096 and hold [[Grouped-query attention]] with 32 query heads and 8 key and value heads of dimension 128, feed-forward blocks of width 12288 under a [[SwiGLU]] activation, [[RMSNorm]] before each sub-block and a residual connection around it; positions are encoded by [[RoPE]], and queries and keys are normalized before their product. The released weights count 8,190,735,360 parameters, and the configuration of the released weights gives a vocabulary of 151,936 tokens and a longest position of 40,960, where Section 2 of the report gives the series a tokenizer of 151,669 tokens and Table 1 a context of 128K, which the model card of the released weights gives as 32,768 tokens natively and 131,072 with YaRN. What the report makes of the series is one model that answers in either of two modes: it thinks at length or answers directly, and the user chooses.

```quote
The architecture of the Qwen3 dense models is similar to Qwen2.5 (Yang et al., 2024b), including using Grouped Query Attention (GQA, Ainslie et al., 2023), SwiGLU (Dauphin et al., 2017), Rotary Positional Embeddings (RoPE, Su et al., 2024), and RMSNorm (Jiang et al., 2023) with pre-normalization. [...] The Strong-to-Weak Distillation pipeline is specifically designed to optimize lightweight models, encompassing 5 dense models (Qwen3-0.6B, 1.7B, 4B, 8B, and 14B) and one MoE model (Qwen3-30B-A3B).
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, at the address in `config`. It agrees with Table 1 of the report on the 36 layers, the 32 query heads and 8 key and value heads, the untied input and output embeddings and the dense architecture, and it gives what Table 1 does not: the width of 4096, the feed-forward width of 12288, the head dimension of 128 and the vocabulary of 151,936 tokens.
- `config` gives `max_position_embeddings` as 40960, so the entry keeps the configuration's 40,960 for `context-length`. Table 1 gives Qwen3-8B a context of 128K and the model card of the released weights gives it as "32,768 natively and 131,072 tokens with YaRN"; the report's account is that pre-training ends at a sequence length of 32,768 and that YaRN and Dual Chunk Attention give a four-fold increase in sequence length capacity during inference.
- `vocabulary` is the configuration's `vocab_size` of 151,936, the number of rows of the embedding table of the released weights. Section 2 of the report gives the tokenizer a vocabulary of 151,669 tokens, and the released `tokenizer.json` gives 151,643 byte-pair-encoding entries, ids 0 to 151,642, with 26 added special tokens over them, ids 151,643 to 151,668.
- The report gives Qwen3-8B 8 billion parameters in Tables 6, 17 and 18, which list it with 8 billion total and 8 billion activated parameters; the exact count is not in the report. The safetensors record of the model card counts 8,190,735,360 parameters of the released checkpoint in bfloat16, and the entry gives that number; the model card also gives 8.2B rounded and 6.95B without the embeddings.
- The report names no optimizer, no learning-rate schedule, no batch size, no training precision and no number of pre-training tokens for one model, so `optimizer`, `schedule`, `batch-size`, `precision` and `training-tokens` are left empty. It says the learning rate and the batch size of each model were set by scaling laws, that the three stages trained on over 30 trillion, about 5 trillion and hundreds of billions of tokens, and that the three stages together used 36 trillion tokens; it does not say how many tokens one model of the series saw, and `data` gives the figure of the series rather than of this model.
- The report says nothing about a multi-token prediction, and `multi-token-prediction` is left empty rather than read a `no` into a silence. The released checkpoint is in bfloat16, which is the format of the weights and not a statement about training.
- Every block uses the same token mixer, grouped-query attention, so `layer-pattern` is left empty: the layers do not alternate. The model is dense, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty.
- The report does not describe the residual connections in words. Each block of the released checkpoint adds its attention output to its input and its feed-forward output to its input, which is the connection of [[Residual connection]]; the block holds `input_layernorm`, `self_attn`, `post_attention_layernorm` and `mlp`, as the weight names of the checkpoint list them.
- `released` is the month the weights went out. The repository of the post-trained weights was created on 2025-04-27 with no file but a README, and the commit of 2025-04-28 carries the five shards of the checkpoint, the configuration and the licence in its card; the report is dated 2025-05-14. The licence is Apache 2.0, as the report and the model card both say.
- Qwen3-8B is one of the five dense models the report names as the ones the strong-to-weak distillation is designed to optimise: an off-policy phase on teacher outputs generated with both modes, then an on-policy phase in which the student aligns its logits with a teacher's by minimising the KL divergence. The report names the two models a student's teacher is drawn from, Qwen3-32B and Qwen3-235B-A22B, and no one model as the teacher of Qwen3-8B, so `distilled-from` is left empty. The catalogue has no value for distillation, so `post-training` is left empty too: the four-stage pipeline of long chain-of-thought cold start, reasoning reinforcement learning with GRPO, thinking-mode fusion and general reinforcement learning is described for the flagship models, and the report names no reinforcement learning for Qwen3-8B itself. The distillation is named here.
- The reasoning modes are the report's: `/think` and `/no_think` in the user query select them, the model answers in thinking mode by default, and the length of the thinking can be cut short by a budget; the released model card says the same, with `enable_thinking` as the switch and its default `True`.
- The configuration also gives `rope_theta` as 1,000,000, `rms_norm_eps` as 1e-6, no attention bias and no sliding window, which is what the report's account of the raised rotary base frequency and of the removal of the QKV bias amounts to in numbers.
