---
type: definition
kind: object
family: trained-model
summary: "Alibaba's Qwen team's 72-billion-parameter dense decoder-only language model of May 2024, released with open weights and pretrained on 7 trillion tokens."
axis: architecture
source: "[[yang2024qwen2]]"
locator: "Section 2.2.1; Table 1; Sections 3.1 and 3.2"
# Release
developer: "Qwen Team, Alibaba Group"
released: "2024-05"
open-weights: yes
license: "Tongyi Qianwen"
modalities: [text]
config: https://huggingface.co/Qwen/Qwen2-72B/raw/main/config.json
# Size
parameters: 72706203648
active-parameters:
layers: 80
width: 8192
ffn-width: 29568
head-dimension: 128
attention-heads: 64
key-value-heads: 8
vocabulary: 151646
context-length: 131072
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: ["[[RoPE]]", "[[YaRN]]"]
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
training-tokens: 7e12
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "A new large-scale high-quality multilingual dataset of over 7 trillion tokens, built from 3 trillion tokens of Qwen1.5 with more code, mathematics and multilingual data in about 30 languages, filtered by refined heuristic and model-based methods, with Qwen models used to filter low-quality data and to synthesize high-quality data, the mixture of sources and domains tuned on scaled-down models, and high-quality multi-task instruction data added; the concluding phase of pre-training extended the context from 4,096 to 32,768 tokens"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Qwen2-72B** is the 72-billion-parameter dense decoder-only language model that the Qwen team of Alibaba released with open weights in May 2024, the largest of the five models of the Qwen2 series. Its 80 blocks are Transformer layers with causal attention, each holding [[Grouped-query attention]] — 64 query heads over 8 key and value heads of dimension 128 — and a dense feed-forward block of width 29,568 with the [[SwiGLU]] activation; positions enter through [[RoPE]] and are extended to 131,072 tokens with [[YaRN]] and Dual Chunk Attention, the blocks use [[RMSNorm]] with pre-normalization, and the attention carries a query, key and value bias. The released weights hold 72,706,203,648 parameters in BF16 over a tokenizer of 151,646 tokens; the configuration sets the context to 131,072 tokens, which the report reaches with YARN and Dual Chunk Attention, the raising of the rotary base to 1,000,000 belonging to the pre-training phase that took the context from 4,096 to 32,768 tokens. It was pretrained on a multilingual dataset of over 7 trillion tokens, with the context extended from 4,096 to 32,768 tokens in the concluding phase of pre-training.

```quote
The architecture of the Qwen2 dense models comprises multiple Transformer layers, each equipped with causal attention mechanisms and feed-forward neural networks (FFNs). [...] Moreover, we follow Qwen with the usage of SwiGLU (Dauphin et al., 2017) for activation, Rotary Positional Embeddings (RoPE, Su et al., 2024) for positional embedding, QKV bias (Su, 2023) for attention, RMSNorm (Jiang et al., 2023b) and pre-normalization for training stability. [...] Based on these enhancements, the pre-training data was expanded from 3 trillion tokens in Qwen1.5 (Qwen Team, 2024a) to 7 trillion tokens. [...] All Qwen2 dense models, excluding Qwen2-0.5B, were pre-trained on this large-scale dataset of over 7 trillion tokens.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, which the entry links to under `config`: a hidden size of 8192, 80 layers, 64 attention heads, 8 key-value heads, an intermediate size of 29,568, `tie_word_embeddings` false, `max_position_embeddings` 131072, `rope_theta` 1000000, `hidden_act` `silu` and `rms_norm_eps` 1e-5. It agrees with Table 1 of the report on the depth, the width, the head counts, the intermediate size, the untied embeddings and the number of pretraining tokens.
- The input embedding and the output layer are untied, which is the `False` of the "Embedding Tying" row of Table 1 of the report and the `tie_word_embeddings` false of the configuration.
- The configuration's `vocab_size` is 152,064, the number of rows of the padded embedding matrix of the released weights. The entry gives the tokenizer's count instead: the report states 151,643 regular tokens and 3 control tokens, 151,646 in all, which is the number of Table 1 and of the tokenizers of the Qwen2 series, and the model card of the repository counts the same vocabulary.
- The head dimension of 128 is that of Table 1 of the report; the configuration gives none, and its width of 8192 over 64 query heads gives 128 as well.
- The parameter count is the exact total of the released safetensors files, 72,706,203,648 in BF16, read from the Hugging Face API for `Qwen/Qwen2-72B`; the report calls the model a 72B model. `active-parameters` is empty: every parameter of a dense model acts on a token, and no source gives a count of the parameters that act on one.
- The report states the SwiGLU activation and RMSNorm with pre-normalization and calls the blocks "Transformer layers", without saying which part of a layer the norm precedes or how many sub-layers a block has; the entry records that the blocks use [[RMSNorm]] with pre-normalization, as the report says. The released weights carry one `input_layernorm` and one `post_attention_layernorm` per layer, so each of the two sub-layers of a block is preceded by a norm; the report does not name the residual connection, and the entry records the standard [[Residual connection]] of that architecture, as the sibling entries of Qwen2.5 do.
- The report extends the context to 131,072 tokens with YARN and Dual Chunk Attention; the configuration sets the rotary base to 1,000,000 and has no `rope_scaling` entry. The entry links [[RoPE]] and [[YaRN]] and records in the body what the two mechanisms do; Dual Chunk Attention has no entry of the catalogue.
- The report gives no pretraining optimizer, learning-rate schedule, batch size or numerical precision for the 72B model, so those properties are empty; its `torch_dtype` of `bfloat16` is the format of the released weights and not a statement about training. The report describes no multi-token prediction, so `multi-token-prediction` is empty rather than set to false.
- The report's post-training — supervised fine-tuning on more than 500,000 examples, then direct preference optimization offline and online, with an Online Merging Optimizer — is described for the Qwen2 series as a whole: Section 1 says that all models underwent the supervised fine-tuning and direct preference optimization. This entry is the base checkpoint `Qwen/Qwen2-72B`, which the repository calls "the 72B Qwen2 base language model", and it records the pretraining of that checkpoint; the alignment pipeline is described for the series, so `post-training`, `reasoning-mode` and `distilled-from` are empty.
- The model is dense: it has no routed experts, no shared experts and no routing, and every feed-forward block is dense, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are empty. No source states a query-key normalization, so `qk-norm` is empty.
- The release date, the licence and the open weights are those of the repository and of the report: the report says the weights are openly available on Hugging Face and ModelScope, the repository carries the Tongyi Qianwen LICENSE AGREEMENT and its front matter names the licence `tongyi-qianwen`, and the weights are downloadable without a licence acceptance. The report gives no release date; the commit log of the repository dates the upload of the weights to 22 May 2024, so `released` carries the month "2024-05".
- The report's 7 trillion tokens are the pretraining corpus of every dense Qwen2 model except the 0.5B; the concluding phase of pre-training extended the context from 4,096 to 32,768 tokens.
