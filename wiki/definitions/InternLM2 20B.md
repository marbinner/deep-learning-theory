---
type: definition
kind: object
family: trained-model
summary: "The 20B member of Shanghai AI Laboratory's InternLM2 family, an open-weight dense Transformer language model of January 2024 with 48 blocks, grouped-query attention and a 32,768-token context."
axis: architecture
source: "[[cai2024internlm2]]"
locator: "Section 2.2; Section 3.2.2, Table 3; Section 3.3"
# Release
developer: Shanghai AI Laboratory
released: "2024-01"
open-weights: true
license: "other: Apache-2.0 for the code, and the weights open for academic research and, on application, free commercial use"
modalities: text
config: https://huggingface.co/internlm/internlm2-20b/raw/main/config.json
# Size
parameters: 1.9861149696e10
active-parameters:
layers: 48
width: 6144
ffn-width: 16384
head-dimension:
attention-heads: 48
key-value-heads: 8
vocabulary: 92544
context-length: 32768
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
training-tokens:
optimizer: "[[AdamW]]"
schedule: "[[Cosine decay]]"
batch-size: "5M tokens (Table 3 gives 5M; Section 2.1 measures a global batch size in tokens)"
precision: [bf16]
multi-token-prediction:
data: "English and Chinese web pages, papers, patents and books, code from GitHub and public datasets, and long-context texts; Table 1 gives books, technical literature and web pages by bytes, with English and Chinese web pages 86.46% of the bytes tabulated, Table 2 gives the code in three quality bands, and 24.4 billion tokens of the three-phase total are the capability-specific data of the third phase (Sections 3.1 and 3.3.3)."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**InternLM2 20B** is a dense Transformer language model that Shanghai AI Laboratory released with open weights, the 20B member of the InternLM2 family. It follows the LLaMA architecture, with [[RMSNorm]] before each of its two sub-blocks, a [[Residual connection]] around each, [[SwiGLU]] feed-forward blocks, and [[Grouped-query attention]] with [[RoPE]], which the report extends to a base of 1,000,000 for long contexts. Its 48 blocks have a residual width of 6,144 and a feed-forward width of 16,384; each attention layer has 48 query heads and 8 key-value heads, and the released configuration gives a vocabulary of 92,544 tokens and 32,768 positions. It was trained with [[AdamW]] at a peak learning rate of $3 \times 10^{-4}$ and a [[Cosine decay|cosine decay]] to 10% of it; the pre-training ran in three phases, about 90% of the steps on texts of up to 4K tokens and about 9% on texts of up to 32K, and 24.4 billion tokens of the total are the capability-specific data of the third phase. The report gives the total pre-training tokens of the three sizes together as 2.0 to 2.6 trillion and no count for the 20B model alone. The released checkpoint, `internlm/internlm2-20b`, is the model after that phase; InternLM2-Chat-20B is a separate variant, supervised-fine-tuned from the base model before the enhancement phase and then aligned with COOL RLHF.

```quote
LLaMA (Touvron et al., 2023a) builds on Transformer architecture by replacing LayerNorm (Ba et al., 2016) with RMSNorm (Zhang & Sennrich, 2019) and setting the activation function to SwiGLU (Shazeer, 2020), resulting in improved training efficiency and performance. [...] InternLM2 aims to infer beyond 32K context, therefore, InternLM2 series models all choose Grouped-Query Attention (GQA) (Ainslie et al., 2023), so that it can infer both in high speed and low GPU memory with very long contexts.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, `config.json`, at the address in `config`: 48 layers, a hidden size of 6,144, an intermediate size of 16,384, 48 attention heads, 8 key-value heads, a maximum of 32,768 positions, a RoPE base of 1,000,000, untied input and output embeddings, and `hidden_act` of SiLU. It agrees with Table 3 of the report on the depth of 48, the width of 6,144, the 8 key-value heads and a ratio of 6 query heads per key-value head, which gives the 48 query heads.
- The report gives no parameter count beyond the name of the model; the repository of the released weights records `total_size` 39,722,299,392 bytes in the weight index, which at two bytes a parameter in bfloat16 is 19,861,149,696 parameters, the count in `parameters`.
- Section 3.2.1 gives the vocabulary under 100,000 as 60,004 tokens of the cl100k vocabulary, 32,397 Chinese tokens and 147 spare tokens, which sum to 92,548; the configuration gives 92,544, and the entry follows the configuration.
- The report does not state the head dimension; the configuration's width of 6,144 over 48 query heads gives 128, which the entry leaves out because no source states it.
- `norm-placement` is not stated in the report; the released implementation applies `attention_norm` and `ffn_norm` before the attention and the feed-forward block, so the entry records pre-normalization from the code. The implementation carries no query-key normalization, and the entry leaves `qk-norm` empty.
- The report gives the total pre-training tokens of the three sizes together as 2.0 to 2.6 trillion, not the count of the 20B model alone, so `training-tokens` is left empty.
- The report advertises a 200k context window, reached by positional-encoding extrapolation and measured on the "Needle-in-a-Haystack" test, whose haystack length is measured in tokens; the model card gives 200,000 characters. The configuration of the released weights sets `max_position_embeddings` to 32,768, and the entry records that trained length.
- `released` is the month in which the repository of the released weights was created, 2024-01-12; the technical report appeared in March 2024.
- The licence is the one the model card states: the code is under Apache-2.0, and the weights are open for academic research and, on an application, for free commercial use.
- The repository `internlm/internlm2-20b` is the recommended base checkpoint after the third pre-training phase. InternLM2-Chat-20B is a separate repository, so the entry leaves `post-training` empty and the body names the variant.
- The report's Table 3 gives the 20B batch size as 5M without a unit; Section 2.1 states a global batch size in tokens, and the entry keeps that reading.
