---
type: definition
kind: object
family: trained-model
summary: "Zhipu AI's open-weight 9.4-billion-parameter dense language model of June 2024, with 40 blocks and a context of 8,192 tokens."
axis: architecture
source: "[[glm2024chatglm]]"
locator: "Section 1; Section 2, Architecture"
# Release
developer: Zhipu AI
released: "2024-06"
open-weights: true
license: glm-4
modalities: text
config: https://huggingface.co/zai-org/glm-4-9b/raw/main/config.json
# Size
parameters: 9.399951392e9
active-parameters:
layers: 40
width: 4096
ffn-width: 13696
head-dimension: 128
attention-heads: 32
key-value-heads: 2
vocabulary: 151343
context-length: 8192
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
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 1e13
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "Webpages, Wikipedia, books, code and research papers, mostly in English and Chinese, with a small corpus from 24 languages"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**GLM-4-9B** is Zhipu AI's open-weight 9-billion-parameter dense Transformer language model of the GLM-4 series, released in June 2024 as the base checkpoint. Its 40 blocks have a residual width of 4,096; each holds [[Grouped-query attention]] with 32 query heads of dimension 128 and 2 key and value heads, and a feed-forward block with [[SwiGLU]] of width 13,696, and the released implementation puts [[RMSNorm]] before each of the two sub-blocks, adds the output of each to its input through the [[Residual connection]], and carries no bias except in the query, key and value projections. Positions enter through [[RoPE]], which the report extends to a two-dimensional form, and the report sets the feed-forward width to 10/3 of the hidden size to keep the model size, since grouped-query attention uses fewer parameters than multi-head attention. It was pretrained on approximately ten trillion tokens of a multilingual corpus that is mostly Chinese and English, with a small corpus from 24 languages; the released configuration gives it 8,192 positions and a tokenizer of 151,343 tokens, and its input and output embeddings are untied.

```quote
GLM-4-9B is pre-trained on approximately ten trillion tokens of multilingual corpus with a context length of 8192 (8K) and post-trained with the same pipeline and data used for GLM-4 (0520). [...] RMSNorm and SwiGLU: We adopted RMSNorm and SwiGLU to replace LayerNorm and ReLU, respectively. [...] Rotary positional embeddings (RoPE): We extended the RoPE to a two-dimensional form to accommodate the 2D positional encoding in GLM. [...] Group Query Attention (GQA): We replaced Multi-Head Attention (MHA) with Group Query Attention (GQA) to cut down on the KV cache size during inference. Given GQA uses fewer parameters than MHA, we increased the FFN parameter count to maintain the same model size, i.e., setting $d_{\mathrm{ffn}}$ to 10/3 of the hidden size.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, `config.json`, at the address in `config`, which gives a hidden size of 4,096, 40 layers, 32 attention heads, 2 key and value groups of 128 channels each, a feed-forward width of 13,696, an embedding matrix of 151,552 rows, a sequence length of 8,192, RMSNorm and untied input and output embeddings.
- The report says that the feed-forward width is set to 10/3 of the hidden size, which would be about 13,653 for a width of 4,096; the released configuration gives 13,696, and the entry follows the configuration, which describes the released weights. The 151,552 of the configuration's `padded_vocab_size` is the number of rows of the embedding matrix, of which the last 209 are unused: the tokenizer file has 151,329 pieces and 14 added special tokens, 151,343 in all.
- The report calls the model a 9B model and gives no parameter count. The repository of the released weights records 9,399,951,392 parameters in bfloat16, which include the two embedding matrices; the entry takes that count.
- `released` is the month of the date that Table 1 of the report gives for GLM-4-9B, 2024-06-05; the repository of the released weights was created on 2024-06-04.
- The licence of the weights is `glm-4`, as the [model card](https://huggingface.co/zai-org/glm-4-9b) and the repository metadata give it, with the licence file in the repository.
- The report gives a context length of 8,192 for the pretraining of GLM-4-9B and describes the openly released model as having 128K and 1M context lengths (Section 1); it also separately provides GLM-4-9B-Chat-1M with 1M. The configuration's `seq_length` is 8,192, and the model card gives 8K to the base version held by the repository cited here and 128K to GLM-4-9B-Chat.
- The report says GLM-4-9B is post-trained with the same pipeline and data as GLM-4 (0520), which Section 2 describes as supervised fine-tuning and reinforcement learning from human feedback, but the repository that this entry describes holds the base checkpoint, which the model card calls the base version. `post-training` is therefore left empty, as for the other base checkpoints of the catalogue; GLM-4-9B-Chat is a separate model.
- The model is dense: it has no routed experts, no shared experts and no routing, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty, and every block uses the same grouped-query attention, so `layer-pattern` is empty.
- The report gives no optimizer, learning-rate schedule, batch size or training precision, and the released checkpoints are in bfloat16, which says nothing of the precision of training; `optimizer`, `schedule`, `batch-size` and `precision` are left empty. The report does not mention multi-token prediction, so `multi-token-prediction` is left empty rather than set to false.
- No source states a query-key normalization, so `qk-norm` is left empty; the configuration's `apply_query_key_layer_scaling` scales the attention scores and is not a normalization.
- The report describes the architecture of the GLM-4 series as a whole and gives the width of the feed-forward blocks and the arrangement of the normalization only through the configuration and the released implementation, which applies `input_layernorm` before the attention and `post_attention_layernorm` before the feed-forward block and adds each sub-block's output to its input.
- The pretraining corpus is described for the GLM-4 models rather than for GLM-4-9B alone, and the number of tokens is the report's "approximately ten trillion".
