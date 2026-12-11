---
type: definition
kind: object
family: trained-model
summary: "Zhipu AI's 106-billion-parameter mixture-of-experts language model, the compact member of the GLM-4.5 series, with 12 billion active parameters and a thinking and a direct mode."
axis: architecture
source: "[[glm2025agentic]]"
locator: "Abstract; Section 2.1, Table 1; Sections 2.4 and 3.2"
# Release
developer: Zhipu AI
released: "2025-07"
open-weights: true
license: MIT
modalities: text
config: https://huggingface.co/zai-org/GLM-4.5-Air/raw/main/config.json
# Size
parameters: 1.06e11
active-parameters: 1.2e10
layers: 46
width: 4096
ffn-width: 1408
head-dimension: 128
attention-heads: 96
key-value-heads: 8
vocabulary: 151365
context-length: 131072
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
positional-encoding: "[[RoPE]]"
qk-norm: false
# Feed-forward
activation: "[[SiLU]]"
experts: 128
active-experts: 8
shared-experts: 1
routing: "[[Auxiliary-loss-free load balancing]]"
dense-layers: 1
# Residual stream
normalization: "[[RMSNorm]]"
# Pretraining
optimizer: "[[Muon]]"
schedule: "[[Cosine decay]]"
multi-token-prediction: true
# Post-training
post-training: "[[Group relative policy optimization]]"
reasoning-mode: switchable
review: draft
---

**GLM-4.5-Air** is Zhipu AI's open-weight mixture-of-experts language model of the GLM-4.5 series: 106 billion parameters, of which 12 billion act on one token. Its 46 blocks are one dense layer followed by 45 mixture-of-experts layers, and each of those sends a token to 8 of 128 routed experts and to one shared expert, with a residual width of 4096 and experts of width 1408; the single dense layer has a feed-forward width of 10,944. Every block has [[Grouped-query attention]] with 96 query heads of dimension 128 and 8 key and value heads, partial [[RoPE]], [[RMSNorm]] and feed-forward blocks that use [[SiLU]]; an additional mixture-of-experts layer is the multi-token-prediction layer, which the report uses for speculative decoding at inference. The released files give a context length of 131,072 tokens, a tokenizer of 151,365 tokens and untied input and output embeddings, and the configuration sets QK-norm off. The report trains its models with the [[Muon]] optimizer and a warm-up followed by [[Cosine decay]], and post-trains them by supervised fine-tuning and reinforcement learning on a [[Group relative policy optimization|GRPO]] objective without the KL term; the model answers at length in a thinking mode for complex reasoning and directly for quick responses.

```quote
We present GLM-4.5, an open-source Mixture-of-Experts (MoE) large language model with 355B total parameters and 32B activated parameters, featuring a hybrid reasoning method that supports both thinking and direct response modes. [...] We release both GLM-4.5 (355B parameters) and a compact version, GLM-4.5-Air (106B parameters), to advance research in reasoning and agentic AI systems.
```

## Remarks

- The architectural numbers are those of the published configuration of the released weights, `config.json`, at the address in `config`. It agrees with Table 1 of the report on the number of dense and mixture-of-experts layers, the hidden dimension, the dense and expert widths, the attention heads, the key-value heads, the experts and the absence of QK-norm, and with Section 2.4 on the context length of 131,072; it adds the rotary factor of 0.5, the untied embeddings and the 151,552 rows of the embedding matrix.
- The report's Section 2.1 says that the series incorporates QK-norm, while Table 1 gives QK-norm as No for GLM-4.5-Air and the configuration sets `use_qk_norm` to false. The entry follows the configuration and the table.
- The 106 billion of the report counts the multi-token-prediction layer but not the word embeddings and the output layer (Table 1). The safetensors files of the released weights hold 110,468,824,832 numbers, which includes the two embedding matrices of 151,552 rows of width 4096.
- The tokenizer of the released weights has 151,365 tokens: 151,329 in the byte-pair vocabulary and 36 added special tokens. The configuration's `vocab_size` of 151,552 is the number of rows of the embedding matrix, of which the last 187 are unused.
- `ffn-width` gives the 1,408 of one routed expert. The single dense layer of the first block has a feed-forward width of 10,944, and the report gives both numbers in Table 1.
- The report gives the pre-training hyper-parameters and the post-training once for the series and states the 23 trillion tokens of the abstract for GLM-4.5. It does not say how many tokens GLM-4.5-Air was trained on, or with which batch size and precision, and it describes the pre-training corpus for the series rather than for this model alone, so `training-tokens`, `batch-size`, `precision` and `data` are left empty.
- The report does not state where the normalization stands relative to each block, nor the residual connection, so `norm-placement` and `connection` are left empty.
- The 46 blocks of the configuration are the 1 dense and 45 mixture-of-experts layers. The multi-token-prediction layer is an additional block, `num_nextn_predict_layers` = 1, which the report counts apart from the 46 and uses for speculative decoding at inference.
- The MIT licence of the weights, the 106 billion total and 12 billion active parameters and the two reasoning modes are those of the [model card](https://huggingface.co/zai-org/GLM-4.5-Air) of the released weights.
- The Hugging Face repository that holds the weights was created on 2025-07-20, which is the basis of `released`.
