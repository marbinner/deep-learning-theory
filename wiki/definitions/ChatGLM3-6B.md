---
type: definition
kind: object
family: trained-model
summary: "Zhipu AI and Tsinghua KEG's open 6-billion-parameter dialogue model of October 2023, the third generation of ChatGLM, which added function call and code interpreter."
axis: architecture
source: "[[glm2024chatglm]]"
locator: "Section 1; Table 1"
# Release
developer: "Zhipu AI and Tsinghua KEG"
released: "2023-10-27"
open-weights: yes
license: "ChatGLM3-6B License"
modalities: text
config: https://huggingface.co/zai-org/chatglm3-6b/raw/main/config.json
# Size
parameters: 6243584032
active-parameters:
layers: 28
width: 4096
ffn-width: 13696
head-dimension: 128
attention-heads: 32
key-value-heads: 2
vocabulary: 64798
context-length: 8192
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

**ChatGLM3-6B** is Zhipu AI and Tsinghua KEG's open-weight dialogue language model of October 2023, the third generation of the ChatGLM family; the report says it topped 42 benchmarks across semantics, mathematics, reasoning, code, and knowledge, and that from this generation on ChatGLM supports function call, code interpreter, and complex agent tasks ([[glm2024chatglm]], Section 1). Its 28 blocks of width 4,096 hold [[Grouped-query attention]] with 32 query heads of dimension 128 sharing 2 key and value heads, and a feed-forward block of width 13,696 with the [[SwiGLU]] activation; [[RMSNorm]] stands before each of the two sublayers, each sublayer's output is added to its input through a [[Residual connection]], and positions enter through [[RoPE]] applied to the queries and keys. The released configuration gives it 8,192 positions, a tokenizer of 64,798 tokens, and untied input and output embeddings; the safetensors index of the released weights counts 6,243,584,032 parameters, all of which act on every token.

```quote
By further adapting more diverse training datasets, more sufficient training steps, and more optimized training strategies, ChatGLM3-6B topped 42 benchmarks across semantics, mathematics, reasoning, code, and knowledge. Starting from this generation, ChatGLM also supports function call and code interpreter, as well as complex agent tasks
```

> [!notation]
> - $N$ — the number of blocks of a transformer.

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, `config.json`, at the address in `config`, which gives a hidden size of 4,096, 28 layers, 32 attention heads, 2 key and value groups, a feed-forward width of 13,696, a sequence length of 8,192, RMSNorm (`rmsnorm: true`) and untied input and output embeddings (`tie_word_embeddings: false`). The report gives none of these numbers for ChatGLM3-6B, and its Section 2 describes the architecture of GLM-4 rather than of this model.
- The key and value heads are those of the released implementation, `modeling_chatglm.py`, and of the configuration: `multi_query_attention: true` with `multi_query_group_num: 2`, so the 32 query heads are divided into 2 groups of 16, the heads of each group sharing one key head and one value head of 128 channels; the fused `query_key_value` projection maps 4,096 to 4,608, which is 32 × 128 query channels plus 2 × 128 key and value channels, and the safetensors header holds it at that shape. The entry names [[Grouped-query attention]] for this arrangement of heads, whose key and value heads are shared by groups of query heads rather than by all of them; the report names multi-query attention for the second generation, ChatGLM2-6B, which shared a single key and value head.
- The vocabulary is the 64,789 pieces of the released sentencepiece file `tokenizer.model`, to which the released tokenizer class `tokenization_chatglm.py` adds 9 special tokens — `[MASK]`, `[gMASK]`, `[sMASK]`, `sop`, `eop`, `<|system|>`, `<|user|>`, `<|assistant|>`, `<|observation|>` — 64,798 in all; the configuration's `padded_vocab_size` of 65,024 is the number of rows of the embedding matrix, which `modeling_chatglm.py` builds for the output layer at that size, so the last 226 rows are unused padding. The entry follows the tokenizer, as the definition of the property asks, as the [[ChatGLM-6B]] and [[GLM-4-9B]] entries do.
- `parameters` is the count the safetensors index of the released weights records, 6,243,584,032 in float16, which include the two embedding matrices over the 65,024 rows; the report gives no parameter count for this model, and the model card says only "6B parameters". The model is dense, so `active-parameters` is left empty, as no source states it apart from the total, and `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty: every block holds the same attention and one feed-forward block, so `layer-pattern` is empty.
- The activation is [[SwiGLU]] as the released code runs it: the `MLP` class projects the hidden state to twice the feed-forward width and multiplies the sigmoid-linear unit of the first half by the second half (`F.silu(x[0]) * x[1]`), with the feed-forward width of 13,696 the width of the product. The report's Section 2 names SwiGLU among the design choices of the GLM-4 models rather than of this one, and the entry reads it from the released code, as it reads the grouped-query attention and the RMSNorm.
- The normalization is [[RMSNorm]] with pre-normalization: `GLMBlock` builds `input_layernorm` and `post_attention_layernorm` as RMSNorm layers (`LayerNormFunc = RMSNorm if config.rmsnorm else LayerNorm`, and `rmsnorm: true`), applies the first before the attention and the second before the feed-forward block, and adds each sublayer's output to its input without a scale; a `final_layernorm` closes the network. This is where the entry differs from [[ChatGLM-6B]], whose released code scaled each residual by $\sqrt{2N}$ times the normalized input, $N$ standing for the number of blocks, as [[DeepNorm]] does: the code of ChatGLM3-6B carries no such scale, and the report says nothing of DeepNorm for this model.
- Positions enter through [[RoPE]]: the configuration sets `original_rope: true`, and the code rotates each query and key by the rotary embedding of its position, with the rotation applied to every one of the 128 channels of a head. The report says GLM-4 extends RoPE to a two-dimensional form for the 2D positional encoding of GLM (Section 2); the released code of this model has no such extension and no `position_encoding_2d` in its configuration.
- `qk-norm` is left empty: no source states a query-key normalization, and the configuration's `apply_query_key_layer_scaling` scales the attention scores by the layer number and is not a normalization, as the [[GLM-4-9B]] entry records for the same setting.
- `released` is the date Table 1 of the report gives for ChatGLM3-6B-Base, 2023-10-27; the repository of the released weights was created on 2023-10-25, and its first upload of the weights is dated 2023-10-26. `open-weights` is yes because the weights are distributed from the repository, which the model card says holds them fully open for academic research and allows free commercial use after questionnaire registration; the weights are under the ChatGLM3-6B License, a revocable royalty-free copyright license that bans military and illegal use, while the repository's code is under Apache-2.0 (the model card and `MODEL_LICENSE`). The model card gives the languages of the model as Chinese and English.
- `context-length` is the configuration's `seq_length`, 8,192, which describes the released weights; the repository's README gives the sequence length of ChatGLM3-6B as 8k. The report says the context length of the models was extended to 32K for ChatGLM2 and ChatGLM3 (Section 2), and the repository's README lists a separate long-text release, ChatGLM3-6B-32K, with a 32k sequence length; this entry describes the weights at the address in `config`, which hold 8,192 positions. The configuration's `seq_length` was 32,768 in the first upload of the weights and was set to 8,192 the day after, in the commit "Update config" of 2023-10-26.
- `data` is left empty: the report gives no pre-training data for this model. Its Section 2 describes the pre-training corpus of the GLM-4 models — multilingual documents mostly in English and Chinese, from webpages, Wikipedia, books, code and research papers — without saying that this model was trained on it; the report says the first and second generations were "pre-trained entirely from the beginning" (Section 1) and gives no corpus for the third. The repository's README says the base model ChatGLM3-6B-Base adopted "a more diverse training dataset, more sufficient training steps, and a more reasonable training strategy" without naming the data.
- `training-tokens`, `optimizer`, `schedule`, `batch-size` and `precision` are left empty: the report gives none of them for this model, and the released checkpoints are in float16, which says nothing of the precision of training. The report does not mention multi-token prediction, so `multi-token-prediction` is left empty rather than set to false.
- `post-training` is left empty: no source names a post-training method for the released weights. The report describes the alignment of the GLM-4 models as supervised fine-tuning and reinforcement learning from human feedback (Section 2) and says the second and third generations were pre-trained entirely from the beginning (Section 1), but it names no alignment stage of this model; the model card describes the released model as a dialogue model that supports multi-turn dialogue, function call, code interpreter and agent tasks, without naming a post-training method. The catalogue has no entry for supervised fine-tuning, so even a named stage of that kind could not be linked here. `reasoning-mode` is left empty: no source describes a reasoning mode. `distilled-from` is left empty: no source says the model was distilled.