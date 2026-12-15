---
type: definition
kind: object
family: trained-model
summary: "Zhipu AI's open bilingual 6-billion-parameter chat model of June 2023, the second generation of the ChatGLM family, with grouped key-value attention over 32 query heads and a context of 32,768 tokens."
axis: architecture
source: "[[ChatGLM2-6B model card]]"
locator: "Introduction; the configuration file and the released implementation of the repository"
# Release
developer: "Zhipu AI"
released: "2023-06-25"
open-weights: yes
license: "ChatGLM2-6B License"
modalities: text
config: https://huggingface.co/zai-org/chatglm2-6b/raw/main/config.json
# Size
parameters:
active-parameters:
layers: 28
width: 4096
ffn-width: 13696
head-dimension: 128
attention-heads: 32
key-value-heads: 2
vocabulary: 65024
context-length: 32768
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
training-tokens: 1.4e12
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "Bilingual Chinese and English corpus"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**ChatGLM2-6B** is Zhipu AI's open bilingual (Chinese-English) chat model of June 2023, the second generation of the ChatGLM family: the report says the second and third generations were pre-trained entirely from the beginning ([[glm2024chatglm]], Section 1), and the model card says it uses the hybrid objective function of [[GLM-130B|GLM]] and has undergone pre-training with 1.4T bilingual tokens and human preference alignment training ([[ChatGLM2-6B model card]], Introduction), which improves the first generation by 23% on MMLU, 33% on CEval, 571% on GSM8K and 60% on BBH. The card says FlashAttention extended the base model's context from 2K in ChatGLM-6B to 32K and that the dialogue alignment trained with a context of 8K, and that, based on [[Multi-query attention]] and under the official implementation, the inference speed increased by 42% over the first generation with lower GPU memory use ([[ChatGLM2-6B model card]], Introduction). The released implementation gives every one of the 28 blocks, of width 4,096, [[Grouped-query attention]] of 32 query heads of dimension 128 over 2 shared key and value heads, and a feed-forward block of width 13,696 under the [[SwiGLU]] activation; positions enter through a one-dimensional form of [[RoPE]] of dimension 128; each block normalizes its input with [[RMSNorm]] before the sublayer and adds the sublayer's output to it through a [[Residual connection]], and a final normalization closes the network. The vocabulary has 65,024 tokens, and the input and output embeddings are stored as separate tensors.

```quote
ChatGLM**2**-6B is the second-generation version of the open-source bilingual (Chinese-English) chat model [ChatGLM-6B](https://github.com/THUDM/ChatGLM-6B). [...] ChatGLM2-6B uses the hybrid objective function of [GLM](https://github.com/THUDM/GLM), and has undergone pre-training with 1.4T bilingual tokens and human preference alignment training. The [evaluation results](README.md#evaluation-results) show that, compared to the first-generation model, ChatGLM2-6B has achieved substantial improvements in performance on datasets like MMLU (+23%), CEval (+33%), GSM8K (+571%), BBH (+60%), showing strong competitiveness among models of the same size.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, `config.json`, at the address in `config`, which gives a hidden size of 4,096, 28 layers, 32 attention heads, `kv_channels` 128, a feed-forward width of 13,696, `padded_vocab_size` 65,024, `seq_length` 32,768, `rmsnorm` true, `multi_query_attention` true with `multi_query_group_num` 2, `tie_word_embeddings` false and `add_qkv_bias` true; the released implementation, `modeling_chatglm.py`, runs those settings: a rotary embedding of dimension `kv_channels`, [[RMSNorm]] selected by `rmsnorm`, the [[SwiGLU]] block of the MLP class, and key-value heads expanded to the query heads in the attention. The card names no architecture number of this model, and the report gives none either: its Section 2 describes the architecture of GLM-4, and says of this model only that its context length was extended to 32K; the report does say the context was extended to 32K with FlashAttention and that Multi-Query Attention raised the inference speed by 42% (Section 1).
- `token-mixer` links [[Grouped-query attention]] with 2 groups: the fused `query_key_value` projection maps 4,096 to $4{,}096 + 2 \times 2 \times 128$ channels for query, key and value, and the implementation expands each of the 2 key and value heads to the 16 query heads of its group. The card names [[Multi-query attention]], which is the case of one shared key and value head; the configuration gives 2, so the model's attention is grouped-query with 2 groups. The card reports the 42% inference gain under the official implementation and names Multi-Query Attention for it, linking to the Multi-Query Attention paper.
- `parameters` is left empty: neither the card nor the report states a count for ChatGLM2-6B, so the entry leaves it empty; the count that the configuration of the released weights and the total size of its index give (6,243,584,000) is computed here, not stated by a source. The report gives 6.2 billion for ChatGLM-6B and not for this model, and the name says 6B. The released weights are float16, and the index file of the repository gives their total size as 12,487,168,064 bytes; the architecture above accounts for 6,243,584,000 parameters, 12,487,168,000 of them in the float16 tensors, the 64-byte difference being the rotary `inv_freq` buffer, which is not a parameter. The model is dense, so `active-parameters`, `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty, and every block holds the same attention, so `layer-pattern` is empty.
- `key-value-heads` is 2 and `head-dimension` 128, which the configuration gives as `kv_channels`; the implementation applies the rotary embedding to the queries and the keys of dimension 128. `vocabulary` is the `padded_vocab_size` the implementation builds the embedding and the output layer from. The card does not state the number of pieces of the tokenizer; the released sentencepiece file `tokenizer.model` holds 64,789 pieces, and the padding the configuration's `padded_vocab_size` adds is not stated anywhere. `tied-embeddings` is no: the implementation holds `word_embeddings` and `output_layer` as two separate tensors and does not tie their weights.
- `context-length` is the `seq_length` of the released weights. The card says the base model was extended to 32K and that the dialogue alignment trained with 8K; the repository of July 2023 holds a separate checkpoint `chatglm2-6b-32k` whose card says the 32K context is trained with positional interpolation during the dialogue alignment, which is the version the 8K figure is read against; this entry describes the weights at the address in `config`.
- Positions enter through [[RoPE]] in its one-dimensional form: the implementation builds a rotary embedding of dimension `kv_channels`, `original_rope` true in the configuration, and rotates the queries and the keys by the position of each token, with a single position id per token. This is not the two-dimensional form the report says GLM-4 uses. `qk-norm` is left empty: no source states a query-key normalization, and the code's `apply_query_key_layer_scaling` multiplies the attention scores by the layer number, which is the usual $\frac{1}{\sqrt{d}}$ scaling with $\sqrt{d}$ divided by the layer number, and is not a normalization.
- The feed-forward block is the `MLP` class of the implementation: one projection to twice the feed-forward width, the [[SwiGLU]] activation of the two halves, and the output projection; the configuration's `ffn_hidden_size` of 13,696 is the width of each half. The block carries no bias except in the query, key and value projections, which the configuration's `add_qkv_bias` turns on. The report names no activation for this model.
- The residual stream follows the implementation: `rmsnorm` true selects [[RMSNorm]] with the epsilon of the configuration, $10^{-5}$, before each sublayer — `input_layernorm` before the attention, `post_attention_layernorm` before the feed-forward block — so `norm-placement` is `pre`; the sublayer's output is added to the block input through the [[Residual connection]], with no scaling; and `final_layernorm` closes the network. The report says nothing of the residual of this model.
- `training-tokens` is the card's 1.4T bilingual tokens. The card gives no optimizer, learning-rate schedule, batch size or training precision for the pre-training of this model, and the repository's fine-tuning scripts are not it, so `optimizer`, `schedule`, `batch-size` and `precision` are left empty; the released checkpoints are in float16, which says nothing of the precision of training. `multi-token-prediction` is left empty: no source states whether the hybrid objective of GLM is trained with multi-token prediction. `data` is the corpus the card names, bilingual Chinese and English, and no source gives its composition in more detail.
- `post-training` is left empty: the card names human preference alignment and the report that supervised fine-tuning and reinforcement learning from human feedback aligned the family, but the catalogue has no entry for supervised fine-tuning, and no source states which algorithm the preference alignment ran with. `reasoning-mode` is left empty: no source states whether the model reasons. `distilled-from` is left empty: the report says the second generation was pre-trained entirely from the beginning, not distilled.
- `released` is the date Table 1 of the report gives for ChatGLM2-6B, 2023-06-25; the repository of the weights was created on 2023-06-24. `open-weights` is yes because the weights are distributed from the repository. The weights are under the ChatGLM2-6B License, which grants a revocable royalty-free copyright licence that bans military and illegal use, and the card says free commercial use is allowed after completing a questionnaire, while the card's `协议` section names Apache-2.0 for the code and links to the weights' `MODEL_LICENSE` (the model card and `MODEL_LICENSE`).