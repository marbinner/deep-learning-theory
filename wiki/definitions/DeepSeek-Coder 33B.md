---
type: definition
kind: object
family: trained-model
summary: "DeepSeek's 33-billion-parameter code model, a dense decoder-only Transformer with 62 blocks, grouped-query attention and a 16,384-token context, trained from scratch on 2 trillion tokens."
axis: architecture
source: "[[guo2024deepseekcoder]]"
locator: "Section 3.3, Table 2"
# Release
developer: DeepSeek-AI
released:
open-weights: true
license: DeepSeek License Agreement
modalities: [text]
config: https://huggingface.co/deepseek-ai/deepseek-coder-33b-base/raw/main/config.json
# Size
parameters: 33342991360
active-parameters:
layers: 62
width: 7168
ffn-width: 19200
head-dimension:
attention-heads: 56
key-value-heads: 8
vocabulary: 32000
context-length: 16384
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
norm-placement:
connection:
# Pretraining
training-tokens: 2e12
optimizer: "[[AdamW]]"
schedule: "[[Step decay]]"
batch-size: "3840 (the report gives no unit)"
precision:
multi-token-prediction:
data: "87% source code, 10% English code-related natural language from GitHub Markdown and StackExchange, and 3% Chinese natural language; the source code is from public repositories created before February 2023, covers 87 programming languages and is 798 GB in 603 million files."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**DeepSeek-Coder 33B** is the largest member of DeepSeek's DeepSeek-Coder series of open code models, a dense decoder-only Transformer language model pretrained from scratch on 2 trillion tokens, 87% of them source code from 87 programming languages. It has 62 blocks of width 7168, 56 query heads in [[Grouped-query attention]] with 8 key-value heads, a feed-forward width of 19200 under the [[SwiGLU]] activation, [[RoPE]], a vocabulary of 32,000 tokens and a 16,384-token context, normalized by [[RMSNorm]] as the released configuration's `rms_norm_eps` indicates though the report does not name it, and its attention is computed with FlashAttention v2, as the report states. Its pretraining combines next-token prediction with fill-in-the-middle at a rate of 0.5, which presents a code file as a prefix, a suffix and a middle segment in the prefix-suffix-middle order, and the context is extended by linearly scaling RoPE by 4 with a base frequency of 100,000 over an additional 1,000 steps at a sequence length of 16K. The model is trained with [[AdamW]] under a three-stage learning-rate policy with 2,000 warm-up steps, and the base checkpoint is the starting point of DeepSeek-Coder-Instruct 33B, an instruction-tuned version trained on a further 2 billion tokens.

```quote
We develop a range of models with varying parameters to cater to diverse applications, including models with 1.3B, 6.7B, and 33B parameters. These models are built upon the same framework as the DeepSeek Large Language Model (LLM) outlined by DeepSeek-AI (2024). Each model is a decoder-only Transformer, incorporating Rotary Position Embedding (RoPE) as described by Su et al. (2023). Notably, the DeepSeek 33B model integrates Grouped-Query-Attention (GQA) with a group size of 8, enhancing both training and inference efficiency. Additionally, we employ FlashAttention v2 (Dao, 2023) to expedite the computation involved in the attention mechanism. The architectural details of our models are summarized in Table 2.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, whose address is in `config`, because the report gives them only in Table 2. The configuration agrees with the report on the depth of 62, the width of 7168, the feed-forward width of 19200, the 56 attention heads and the SwiGLU activation, and it gives the 8 key-value heads and the untied input and output embeddings, which the report does not state; the report states the context as 16K in Section 1 and as 16,384 tokens in the Conclusion, and the configuration's 16,384 is that same window.
- The report says that the 33B model uses Grouped-Query Attention "with a group size of 8" (Section 3.3). The configuration gives 56 query heads and 8 key-value heads, which is 7 query heads per key-value head; the entry takes the two head counts from the configuration, which describes the released weights, and does not repeat the report's group size.
- `vocabulary` is the 32,000 of the report (Section 3.2), the number of byte-pair entries of the released [tokenizer.json](https://huggingface.co/deepseek-ai/deepseek-coder-33b-base/raw/main/tokenizer.json). That file adds 22 special tokens, 32,022 in all, and the configuration's `vocab_size` of 32,256 is the number of rows of the embedding matrix, larger than the tokenizer's vocabulary.
- The parameter count is the total in the BF16 safetensors files of the release, 33,342,991,360 (the [model card](https://huggingface.co/deepseek-ai/deepseek-coder-33b-base)); the report and the model card call the model 33B. `active-parameters` is left empty rather than repeating `parameters`, because the model is dense and every parameter acts on every token.
- `head-dimension` is left empty: neither the report nor the configuration states it, although $7168/56 = 128$ follows from the width and the number of query heads.
- `context-length` is the `max_position_embeddings` of the configuration, 16,384. The report says that the RoPE scaling theoretically allows up to 64K tokens but that the model is most reliable within 16K (Section 3.6), so the entry gives the window of the released configuration and not the theoretical limit.
- The feed-forward width is the `intermediate_size` of the configuration and the "Intermediate size" of Table 2, 19200. `activation` is [[SwiGLU]], from Table 2 and the `hidden_act` value `silu` of the configuration. `normalization` is [[RMSNorm]], which neither the report nor the configuration names, but the configuration's `rms_norm_eps` and the `LlamaForCausalLM` architecture of the release are those of a model with RMS normalization.
- `norm-placement`, `connection` and `qk-norm` are left empty: neither the report nor the configuration states where the normalization stands, how the blocks are connected or whether queries and keys are normalized.
- `precision` is left empty: the `torch_dtype` of the configuration is `bfloat16`, the storage format of the released weights, and the report does not state the precision of training.
- `multi-token-prediction` is left empty: the report states next-token prediction and fill-in-the-middle as the two pretraining objectives (Section 3.1), and it does not describe a multi-token prediction objective.
- The optimizer is AdamW with decay rates 0.9 and 0.95; the schedule is a three-stage policy with 2,000 warm-up steps whose rate is scaled down by the square root of one tenth at each stage, to 10% of the initial rate at the end (Section 3.4), which is the rule of [[Step decay]]. The maximum learning rate of the 33B model is 3.5e-4 and the batch size 3840 (Table 2); the table gives no unit for the batch, so `batch-size` repeats it with that caveat.
- The report does not state a release date, and the model card does not either, so `released` is left empty rather than entered as a month that no source states.
- `license` is the DeepSeek License Agreement, version 1.0 of 23 October 2023, given in the LICENSE file of the [release](https://huggingface.co/deepseek-ai/deepseek-coder-33b-base); the card's licence section says that the code repository is under the MIT licence and that the use of the model is subject to the model licence.
- This entry describes the base checkpoint, `deepseek-coder-33b-base`. DeepSeek-Coder-Instruct 33B is a further instruction-tuning of it on 2B tokens with a cosine schedule, 100 warm-up steps and an initial learning rate of 1e-5 (Section 3.7), and is a different release.
- The data are the mixture of Section 2: 87% source code, 10% English code-related natural language from GitHub Markdown and StackExchange and 3% Chinese natural language; the source code is from public repositories created before February 2023, covers 87 programming languages and is 798 GB in 603 million files (Section 2.1, Section 2.4).
