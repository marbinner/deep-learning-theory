---
type: definition
kind: object
family: trained-model
summary: "Meta's 34-billion-parameter code model of August 2023, an autoregressive Llama 2 Transformer with 48 blocks, grouped-query attention and a 16,384-token context, trained on 500B tokens without the infilling objective."
axis: architecture
source: "[[roziere2023code]]"
locator: "Section 2.1, Section 2.2, Section 2.4, Section 2.6, Table 1"
# Release
developer: Meta
released: "2023-08-24"
open-weights: true
license: "Llama 2 Community License Agreement"
modalities: [text]
config: https://huggingface.co/codellama/CodeLlama-34b-hf/raw/main/config.json
# Size
parameters: 3.3743970304e10
active-parameters:
layers: 48
width: 8192
ffn-width: 22016
head-dimension:
attention-heads: 64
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
training-tokens: 5.0e11
optimizer: "[[AdamW]]"
schedule: "[[Cosine decay]]"
batch-size: "4M tokens"
precision:
multi-token-prediction:
data: "A near-deduplicated dataset of publicly available code, 85% of the samples, with 8% natural language related to code and 7% natural language, tokenized with the Llama and Llama 2 byte-pair-encoding tokenizer."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Code Llama 34B** is the 34-billion-parameter member of Meta's Code Llama family, an autoregressive Transformer language model for code released on 24 August 2023. It is initialized from the Llama 2 34B weights and trained on 500B tokens from a code-heavy dataset, 85% code, 8% natural language related to code and 7% natural language, without the infilling objective that the 7B, 13B and 70B models receive; a long-context fine-tuning stage raises the RoPE base period from 10,000 to 1,000,000 and the training sequence length to 16,384 tokens. The released configuration has 48 blocks of width 8,192, 64 query heads sharing 8 key and value heads in [[Grouped-query attention]], a feed-forward width of 22,016 under the [[SwiGLU]] activation, [[RMSNorm]], [[RoPE]] with base 1,000,000, a vocabulary of 32,000 tokens and untied input and output embeddings. It was pretrained with [[AdamW]] under a [[Cosine decay|cosine schedule]] with 1,000 warm-up steps and a batch of 4M tokens, at a peak learning rate of 1.5e-4.

```quote
The Code Llama models constitute foundation models for code generation.
They come in four model sizes: 7B, 13B, 34B and 70B parameters.
The 7B, 13B and 70B models are trained using an infilling objective (Section 2.3), and are appropriate to be used in an IDE to complete code in the middle of a file, for example.
The 34B model was trained without the infilling objective.
All Code Llama models are initialized with Llama 2 model weights and trained on 500B tokens from a code-heavy dataset (see Section 2.2 for more details), except Code Llama 70B which was trained on 1T tokens.
They are all fine-tuned to handle long contexts as detailed in Section 2.4.
```

## Remarks

- The report gives the sizes only as 7B, 13B, 34B and 70B and does not tabulate the layers, widths, heads or vocabulary; the numbers of the architecture are read from the published `config.json` of the released weights, whose address is in `config`. The original repository `codellama/CodeLlama-34b-hf` is ungated, while the `meta-llama/CodeLlama-34b-hf` copy of the same release asks for acceptance of the licence before it serves the file. The keys read are `num_hidden_layers` 48, `hidden_size` 8192, `intermediate_size` 22016, `num_attention_heads` 64, `num_key_value_heads` 8, `vocab_size` 32000, `max_position_embeddings` 16384, `rope_theta` 1000000, `tie_word_embeddings` false, `rms_norm_eps` 1e-5 and `hidden_act` `silu`.
- The report and the configuration agree on the long-context stage: the report raises the RoPE base period from 10,000 to 1,000,000 and trains on 16,384-token sequences (Section 2.4), and the configuration gives `rope_theta` 1000000 and `max_position_embeddings` 16384. The report reports stable behaviour on sequences of up to 100,000 tokens (Section 3.3); `context-length` is the 16,384-token window of the released configuration, and the longer lengths are extrapolation beyond it.
- The report calls the model 34B; the file listing of the release counts 33,743,970,304 parameters in BF16 safetensors, and the entry gives that exact count. `active-parameters` is left empty rather than repeating `parameters`, because the model is dense and every parameter acts on every token.
- `head-dimension` is left empty: the configuration has no key for it, although $8192/64 = 128$ follows from the width and the number of query heads.
- The 34B model is the one size of the base Code Llama models trained without the infilling objective (Section 2.1); the Code Llama - Python models with 7B, 13B and 34B parameters are also trained without it (Section 2.1), and the report's infilling results are for the 7B and 13B models and do not apply to it; although the 70B model is trained with the infilling objective (Section 2.1), the report gives no infilling results for it.
- `activation` is the [[SwiGLU]] of the Llama 2 feed-forward block: the configuration gives `hidden_act` `silu`, and the weight map of the release has the `gate_proj`, `up_proj` and `down_proj` matrices of a gated linear unit. `normalization` is [[RMSNorm]], from `rms_norm_eps`. Neither the report nor the configuration states where the normalization stands or how the blocks are connected, so `norm-placement` and `connection` are left empty; the weight names `input_layernorm` and `post_attention_layernorm` suggest a pre-normalization, but that is the entry's reading and not a statement of either source.
- `precision` is left empty: the `torch_dtype` of the configuration is `bfloat16`, the storage format of the released weights, and the report does not state the precision of training.
- `multi-token-prediction` is left empty: the report says that the 34B model is trained without the infilling objective, and it does not state whether the model predicts more than the next token.
- `post-training` is left empty because this entry describes the base Code Llama model; Code Llama - Instruct is a further fine-tuning of it on about 5B tokens (Section 2.1; Section 2.5), and is a different checkpoint.
- The pretraining data are the Code Llama mixture of Table 1: 85% code, 8% natural language related to code and 7% natural language, with the Llama and Llama 2 byte-pair-encoding tokenizer (Section 2.2). The optimizer is AdamW with decay rates 0.9 and 0.95, the schedule is a cosine schedule with 1,000 warm-up steps ending at 1/30 of the peak, the batch is 4M tokens, and the peak learning rate is 1.5e-4 for the 34B model (Section 2.6).
- The Meta announcement dates the release to 24 August 2023 and says the model is released under the same community licence as Llama 2 ([[Code Llama announcement]]); the model card's licence section gives a custom commercial licence, while its page metadata and the gated agreement name the Llama 2 Community License Agreement, and the card gives the model dates as January to July 2023 ([[Code Llama model card]]).
