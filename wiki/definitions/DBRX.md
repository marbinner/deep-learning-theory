---
type: definition
kind: object
family: trained-model
summary: "Databricks' 132-billion-parameter fine-grained mixture-of-experts language model of March 2024, with 16 experts of which 4 act on each token, released with open weights as databricks/dbrx-base."
axis: architecture
source: "[[cai2024survey]]"
locator: "Table II"
# Release
developer: Databricks
released: "2024-03-27"
open-weights: true
license: Databricks Open Model License
modalities: text
config: https://huggingface.co/databricks/dbrx-base/raw/main/config.json
# Size
parameters: 132e9
active-parameters: 36e9
layers: 40
width: 6144
ffn-width: 10752
head-dimension: 128
attention-heads: 48
key-value-heads: 8
vocabulary: 100352
context-length: 32768
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
positional-encoding: "[[RoPE]]"
# Feed-forward
activation: "[[SwiGLU]]"
experts: 16
active-experts: 4
shared-experts: 0
routing: "[[Sparsely-gated mixture of experts]]"
dense-layers: 0
# Pretraining
training-tokens: 12e12
multi-token-prediction: false
data: "12T tokens of text and code, curated with Databricks tools and mixed by curriculum learning that changes the data mix during training."
review: draft
---

**DBRX** is a decoder-only [[Transformers|Transformer]] language model that Databricks trained by next-token prediction and pretrained on 12 trillion tokens of text and code with a maximum context length of 32,768 tokens. It is a *fine-grained* mixture of experts: a block holds 16 experts and the architecture chooses 4 of them for each token, so that 132 billion parameters are trained in all and 36 billion act on any input. Its blocks use [[Grouped-query attention]] and [[RoPE]], and its feed-forward units are gated linear units whose gate is the SiLU activation, the [[SwiGLU]]. The configuration file of the released weights gives 40 blocks of width 6144, 48 query heads and 8 key and value heads, a head dimension of 128 by the ratio of the width to the query heads, experts of width 10752 and a vocabulary of 100,352 tokens; the tokenizer is that of GPT-4, as the report says, provided by tiktoken. The base model is released with open weights under the Databricks Open Model License; a fine-tuned chat model, DBRX Instruct, is a separate release.

```quote
TABLE II: Comparative configurations of MoE with FFN experts in selected models. Model differentiation in each reference is achieved by using the model size, indicated either by total or activated/total parameter count. Both activated and total expert counts encompass the count of shared experts when utilized. $d_{model}$ is the hidden size, $d_{ffn}$ is the intermediate size of FFNs, $d_{expert}$ is the intermediate size of FFN experts, #L is the number of layers, #H and $d_{head}$ are the number of attention heads and attention head dimensions. [...] DBRX [28] (2024) 36B/132B 4/16 6144 10752 $d_{ffn}$ 40 48 128 1 SwiGLU 0
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, whose keys are `n_layers` 40, `d_model` 6144, `n_heads` 48, `attn_config.kv_n_heads` 8, `ffn_config.ffn_hidden_size` 10752, `ffn_config.moe_num_experts` 16, `ffn_config.moe_top_k` 4, `max_seq_len` 32768, `vocab_size` 100352, `tie_word_embeddings` false and `ffn_config.ffn_act_fn.name` `silu`. Table II of [[cai2024survey|the survey]] gives the same values: 36B activated and 132B total parameters, 4 of 16 experts, hidden size 6144, feed-forward width 10752, experts of the same width, 40 layers, 48 heads of dimension 128, a mixture-of-experts layer in every block, SwiGLU and no shared expert.
- The report of the model is Databricks' [Introducing DBRX: A New State-of-the-Art Open LLM](https://www.databricks.com/blog/introducing-dbrx-new-state-art-open-llm), of 27 March 2024, and the released weights are described by the [model card](https://huggingface.co/databricks/dbrx-base). Neither is on arXiv, so each is cited by its address and its paper note carries that address as `url`; the entry's own `source` is the survey, whose Table II states the configuration. The report gives the 12 trillion tokens of text and code, their processing with Databricks tools and a curriculum that changes the data mix, the context of 32k tokens, rotary position encodings, gated linear units, grouped-query attention, the tokenizer of GPT-4 from tiktoken, the release of the weights and the date; the model card gives the Databricks Open Model License and the text-only input and output.
- The configuration file at the address in `config` is behind Hugging Face's gated access; it was read from public copies of the same file, [this one](https://modelscope.cn/api/v1/models/AI-ModelScope/dbrx-base/repo?Revision=master&FilePath=config.json) and [this one](https://huggingface.co/Undi95/dbrx-base/raw/main/config.json), which agree on every key above. It gives `attn_config.rope_theta` 500000, so the positions are rotary, and 8 key and value heads against 48 query heads, so the attention is grouped-query.
- The configuration has no key for the head dimension. It is 128, the width 6144 divided by the 48 query heads, and the survey's Table II gives the same 128.
- The parameter counts are the report's rounded 132 billion in all and 36 billion active, which Table II of the survey repeats; the configuration does not count parameters. The count of 36 billion is the number that acts on one token, not the number of parameters of the 4 chosen experts alone.
- The report and the configuration say nothing of the normalization layers, of where the normalization stands relative to a block, or of the form of the residual connection, so `normalization`, `norm-placement` and `connection` are left empty. They also give no optimizer, learning-rate schedule, batch size or training precision: the report's "optimization strategy" names no optimizer, and its curriculum learning changes the data mix, not the learning rate. The configuration's `torch_dtype` `bfloat16` is the storage format of the released weights, not a statement about training. These properties are left empty.
- The entry is the base model. The report says only that DBRX Instruct is a fine-tuned version, with no method or data, so `post-training` is left empty; DBRX Instruct is a release of its own and not this entry.
- The report says that the architecture has 16 experts and chooses 4, and the configuration has a single feed-forward configuration of 16 experts that applies to all 40 blocks; it names no expert that sees every token and no dense block, and the survey's Table II gives one mixture-of-experts layer per block and 0 shared experts. The entry therefore gives 0 shared experts and 0 dense layers. The report gives no formula of the router. The configuration sets `ffn_config.moe_jitter_eps` to 0.01 and `ffn_config.moe_loss_weight` and `router_aux_loss_coef` to 0.05, a jitter on the router scores and a weight of a load-balancing loss, which is why the routing links the [[Sparsely-gated mixture of experts]], the family's entry for token-choice top-$k$ gating with a load-balancing loss.
- The quote is from Table II of the survey, which is on arXiv, so `dlt verify` can compare it with the paper; the table's line breaks are not kept.
