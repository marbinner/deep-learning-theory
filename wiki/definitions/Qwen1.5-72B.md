---
type: definition
kind: object
family: trained-model
summary: "Alibaba's Qwen team's 72-billion-parameter dense decoder-only language model of January 2024, the largest model of the Qwen1.5 series until the 110B of April 2024, and the beta version of Qwen2."
axis: architecture
source: "[[Qwen1.5-72B model card]]"
locator: "Introduction; Model Details"
# Release
developer: "Alibaba's Qwen team"
released: "2024-01-23"
open-weights: true
license: Tongyi Qianwen License Agreement
modalities: text
config: https://huggingface.co/Qwen/Qwen1.5-72B/raw/main/config.json
# Size
parameters: 72287920128
active-parameters:
layers: 80
width: 8192
ffn-width: 24576
head-dimension: 128
attention-heads: 64
key-value-heads: 64
vocabulary: 151646
context-length: 32768
tied-embeddings: false
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern: multi-head attention in all 80 layers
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

**Qwen1.5-72B** is Alibaba's Qwen team's dense decoder-only language model of January 2024, the beta version of Qwen2 and the largest model of the Qwen1.5 series until the 110B model of April 2024 ([[Qwen1.5-72B model card]], [[Qwen1.5 announcement]], [[Qwen1.5-110B announcement]]), released with open weights as the base checkpoint `Qwen/Qwen1.5-72B` under the Tongyi Qianwen License Agreement. Its 80 blocks have width 8,192 and hold [[Multi-head attention]] with 64 query heads and 64 key and value heads, a feed-forward block of width 24,576 with the [[SwiGLU]] activation, [[RMSNorm]] with pre-normalization, [[RoPE]] positions with a base of 1,000,000 and the [[Residual connection]], over a tokenizer of 151,646 tokens and a context of 32,768 tokens, which every model of the series supports. What is particular to it is that the beta release did not give it grouped-query attention — its configuration has one key and value head for each query head, against the 32B model's eight — and that the announcement says that the base model outperforms Llama2-70B across all benchmarks and calls its chat counterpart, then the largest open-source model of the series, better than Claude-2.1, GPT-3.5-Turbo-0613, Mixtral-8x7B-Instruct and TULU 2 DPO 70B.

```quote
Qwen1.5 is the beta version of Qwen2, a transformer-based decoder-only language model pretrained on a large amount of data. [...] Qwen1.5 is a language model series including decoder language models of different model sizes. For each size, we release the base language model and the aligned chat model. It is based on the Transformer architecture with SwiGLU activation, attention QKV bias, group query attention, mixture of sliding window attention and full attention, etc. Additionally, we have an improved tokenizer adaptive to multiple natural languages and codes. For the beta version, temporarily we did not include GQA (except for 32B) and the mixture of SWA and full attention.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, which the entry links to under `config`: it gives 80 layers, a hidden size of 8192, 64 query heads, 64 key and value heads, a feed-forward width of 24,576, a maximum of 32,768 positions, a rotary base of 1,000,000, a vocabulary of 152,064 rows and untied input and output embeddings. The model card ([[Qwen1.5-72B model card]]) and the announcement ([[Qwen1.5 announcement]]) give no architecture number beyond the SwiGLU activation, the attention biases, grouped-query attention and the 32K context, so the configuration is the source for every number.
- The card says that the beta release gave grouped-query attention only to the 32B model, and the configuration of this checkpoint confirms it for the released weights: `num_key_value_heads` is 64, one key and value head for each of the 64 query heads, so the released checkpoint uses [[Multi-head attention]] and `token-mixer` names that, as the entries of the other dense Qwen models whose configurations group their heads do. The 110B entry records [[Grouped-query attention]] for its own checkpoint, whose configuration gives 8 key and value heads.
- `parameters` is the exact number of weights in the released checkpoints, 72,287,920,128 in bfloat16, from the safetensors record of the [model card](https://huggingface.co/Qwen/Qwen1.5-72B); the card shows no count in its text, and the model's name and the announcement call it 72B. No source gives a count of the non-embedding parameters.
- `vocabulary` is the number of tokens of the tokenizer, 151,646: the tokenizer file of the released weights lists added tokens with indices up to 151,645, which gives 151,646 tokens, and the Qwen2 report ([[yang2024qwen2]]) says that its tokenizer, which follows Qwen's, has 151,643 regular tokens and 3 control tokens (Section 2.1). The configuration's `vocab_size` is 152,064, the number of rows of the padded embedding matrix, which is larger for distributed training.
- `head-dimension` is not a key of the configuration. It is the width of 8192 divided equally among the 64 query heads, 128; no source states it.
- `training-tokens` is the 3 trillion tokens that the Qwen2 report ([[yang2024qwen2]]) gives for the Qwen1.5 series (Section 3.1); no source gives a separate count for the 72B model, and the card says only that the model is pretrained on a large amount of data.
- `activation` is SwiGLU as the model card names it; the configuration's `hidden_act` is `silu`, which is the gate of the gated linear unit. The three weight matrices of the feed-forward block (`gate_proj`, `up_proj` and `down_proj`) are the three of a SwiGLU block.
- `layer-pattern` is multi-head attention in all 80 layers with full attention: the model card says that the beta release did not include the mixture of sliding-window and full attention, and the configuration sets `use_sliding_window` to false. Its `sliding_window` of 32,768 and `max_window_layers` of 28 are then unused.
- `positional-encoding`, `normalization` and `norm-placement` are [[RoPE]], [[RMSNorm]] and pre-normalization: the configuration names them with `rope_theta` and `rms_norm_eps`, and the Qwen2 report says that Qwen2 follows Qwen in using RoPE and RMSNorm with pre-normalization (Section 2.2.1). The model card calls the architecture a Transformer and does not name the normalization or the position encoding. The released weights carry one `input_layernorm` and one `post_attention_layernorm` per layer, so each of the two sub-layers of a block is preceded by a norm.
- `connection` is the standard [[Residual connection]] of the Transformer block that the model card names; no source of the model describes the connection separately.
- `qk-norm` is left empty: no source states that the queries and keys are normalized before their product, and the configuration has no key for it. The card names the query, key and value biases of the attention, which the released weights carry as `q_proj.bias`, `k_proj.bias` and `v_proj.bias`; the catalogue has no property for a bias.
- The model is dense: it has no routed or shared experts and no routing, and every feed-forward block is dense, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty. `active-parameters` is left empty too, every parameter acting on every token.
- No source gives the optimizer, the learning-rate schedule, the batch size or the numerical precision of pretraining, so `optimizer`, `schedule`, `batch-size` and `precision` are left empty. The configuration's `torch_dtype` of `bfloat16` is the format of the released weights and not a statement about training.
- `data` is left empty: the announcement says that the series has multilingual support but describes no corpus, and the Qwen2 report says only that its own new corpus improves on the corpora of Qwen and Qwen1.5, without giving the composition of the Qwen1.5 corpus (Section 3.1).
- `multi-token-prediction` is left empty: no source states whether the model is trained to predict more than the next token, and the entry does not set it to false.
- The entry is the base checkpoint `Qwen/Qwen1.5-72B`. The announcement says that the alignment of the latest Qwen series uses direct policy optimization and proximal policy optimization, and the card of `Qwen/Qwen1.5-72B-Chat` says in its Training details that its models were pretrained on a large amount of data and post-trained with supervised finetuning and direct preference optimization; the entry leaves `post-training`, `reasoning-mode` and `distilled-from` empty because it is the base checkpoint.
- The 72B model was the largest of the series only until April 2024: the announcement of the 110B ([[Qwen1.5-110B announcement]]) says that Qwen1.5-110B is the largest model in the Qwen1.5 series, and the safetensors records give 111,209,914,368 parameters against this model's 72,287,920,128. The announcement of the series itself lists the 110B among the sizes it open-sources, and calls Qwen1.5-72B-Chat the largest open-source Qwen1.5 model; no source calls the base 72B model the largest of the series.
- `released` is 23 January 2024, the date the repository of the released weights was created; the announcement of the series is dated 4 February 2024. `license` is the title of the licence file of the repository, the Tongyi Qianwen License Agreement, which the card's metadata names `tongyi-qianwen`. `open-weights` is true: the weights are in the repository in bfloat16 and can be downloaded without accepting a licence.
- [[Multi-head attention]], [[SwiGLU]], [[RMSNorm]], [[RoPE]] and [[Residual connection]] are entries of the catalogue that the model is built from.