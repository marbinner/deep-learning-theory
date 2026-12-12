---
type: definition
kind: object
family: trained-model
summary: "DeepSeek's 67-billion-parameter dense decoder-only language model of January 2024, trained from scratch on 2 trillion tokens and released with open weights."
axis: architecture
source: "[[deepseek2024scaling]]"
locator: "Sections 2.1 to 2.3, Table 2"
# Release
developer: DeepSeek-AI
released: "2024-01"
open-weights: true
license: DeepSeek License Agreement
modalities: text
config: https://huggingface.co/deepseek-ai/deepseek-llm-67b-base/raw/main/config.json
# Size
parameters: 6.7e10
active-parameters:
layers: 95
width: 8192
ffn-width: 22016
head-dimension:
attention-heads: 64
key-value-heads: 8
vocabulary: 102400
context-length: 4096
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern: GQA in all 95 layers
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
training-tokens: 2e12
optimizer: "[[AdamW]]"
schedule: "[[Step decay]]"
batch-size: 4608 sequences
precision: [bf16, fp32]
multi-token-prediction:
data: 2 trillion tokens of text, primarily Chinese and English
# Post-training
post-training: "[[Direct preference optimization]]"
reasoning-mode:
distilled-from:
review: draft
---

**DeepSeek LLM 67B** is DeepSeek-AI's dense decoder-only Transformer language model of January 2024, with 67 billion parameters, trained from scratch on 2 trillion tokens primarily in Chinese and English and released with open weights as the base checkpoint `deepseek-ai/deepseek-llm-67b-base`. Its 95 blocks have width 8192, pre-norm [[RMSNorm]], [[Grouped-query attention]] with 64 query heads and 8 key-value heads, [[RoPE]] positional encoding and a [[SwiGLU]] feed-forward network of width 22016, and each sublayer's output is added back to the stream by the [[Residual connection]]. What is particular to it is that its parameters were placed in depth rather than in the width of the feed-forward layers, that the 67B model uses grouped-query attention where the 7B model of the same family uses multi-head attention, and that pre-training used a multi-step learning-rate schedule instead of a cosine one, which the report chose because, when the training scale is adjusted while the model size is kept fixed, the first phase of training can be reused. It was trained with [[AdamW]] on batches of 4608 sequences, in bf16 precision with gradients accumulated in fp32, and the chat model of the family was post-trained by supervised fine-tuning and [[Direct preference optimization]] on helpfulness and harmlessness data.

```quote
The micro design of DeepSeek LLM largely follows the design of LLaMA (Touvron et al., 2023a; Touvron et al., 2023b), adopting a Pre-Norm structure with RMSNorm (Zhang and Sennrich, 2019) function and using SwiGLU (Shazeer, 2020) as the activation function for the Feed-Forward Network (FFN), with an intermediate layer dimension of $\frac{8}{3}d_{model}$. It also incorporates Rotary Embedding (Su et al., 2024) for positional encoding. To optimize inference cost, the 67B model uses Grouped-Query Attention (GQA) (Ainslie et al., 2023) instead of the traditional Multi-Head Attention (MHA).
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights. It agrees with Table 2 of the report on the 95 layers, the width of 8192, the 64 attention heads, the 8 key-value heads and the context length of 4096, and gives the vocabulary of 102,400 tokens, which the report states in Section 2.1, and the untied input and output embeddings, which the report does not state.
- `vocabulary` is the 102,400 of the configuration file, the number of rows of the released embedding matrix. The report says that the tokenizer itself has 100,015 tokens, 100,000 conventional ones and 15 special ones, and that the model's vocabulary was set to 102,400 for training to leave room for further special tokens (Section 2.1).
- The report gives the intermediate dimension of the feed-forward layer as `8/3 d_model`, about 21,845 for a width of 8192. The configuration file gives `intermediate_size` 22,016, and the entry records the configuration because it describes the released weights.
- `head-dimension` is left empty: neither the report nor the configuration file states the width of one attention head. It is 128 if the width of 8192 is divided equally among the 64 heads.
- `qk-norm` is left empty: the report says nothing about normalizing the queries and keys before their product, and the configuration file has no such setting.
- `norm-placement` is `pre`: the report describes the model as "adopting a Pre-Norm structure with RMSNorm".
- `connection` is the [[Residual connection]] of the LLaMA block whose micro design the report says it follows: the output of each sublayer is added to the residual stream, and the normalization of the pre-norm structure stands inside that branch.
- `schedule` names [[Step decay]], whose aliases include multi-step decay. The report calls its schedule a multi-step learning-rate scheduler: the rate reaches its maximum after 2,000 warmup steps, falls to 31.6% of the maximum after 80% of the training tokens and to 10% after 90%, and the last three phases are 80%, 10% and 10% of the tokens.
- `batch-size` is the "Sequence Batch Size" column of Table 2: 4,608 sequences for the 67B model.
- `parameters` is the report's 67 billion, which is the figure in Table 2 and in the abstract. The configuration file does not state a parameter count.
- `released` is the month of the first arXiv version of the report, 5 January 2024. The model card gives no date.
- `license`: the model card's metadata names the licence `deepseek` and points to `LICENSE`; the card's text links to `LICENSE-MODEL`, which is the DeepSeek License Agreement, version 1.0 of 23 October 2023, and which the card calls the Model License; the code repository is under the MIT licence, and the card says that use of the model is subject to the Model License and that commercial use is supported.
- `data`: the report says that the dataset consists of 2 trillion tokens, primarily in Chinese and English, and gives no proportions by source or language (Abstract, Section 1).
- `precision` is bf16 with fp32 gradient accumulation: "we train the model in bf16 precision but accumulate gradients in fp32 precision" (Section 2.4).
- The post-training is that of the chat model: supervised fine-tuning on about 1.5 million instruction instances and then [[Direct preference optimization]] on helpfulness and harmlessness preference pairs (Section 4). The wiki has no entry of the catalogue for supervised fine-tuning to name.
- `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty: the model is dense, with a feed-forward network in every block and no mixture of experts, and the report describes no routing.
- `multi-token-prediction` and `reasoning-mode` are left empty: the report states neither a multi-token objective nor a mode in which the model reasons at length before it answers.
