---
type: definition
kind: object
family: trained-model
summary: "OpenAI's 116.8-billion-parameter open-weight mixture-of-experts reasoning model of August 2025, with 5.1 billion active parameters and a context of 131,072 tokens."
axis: architecture
source: "[[openai2025gptoss]]"
locator: "Section 2, Table 1; Sections 2.1 to 2.5"
# Release
developer: OpenAI
released: "2025-08"
open-weights: true
license: Apache 2.0
modalities: text
config: https://huggingface.co/openai/gpt-oss-120b/raw/main/config.json
# Size
parameters: 1.1683e11
active-parameters: 5.13e9
layers: 36
width: 2880
ffn-width: 2880
head-dimension: 64
attention-heads: 64
key-value-heads: 8
vocabulary: 201088
context-length: 131072
tied-embeddings: false
# Attention
token-mixer: ["[[Grouped-query attention]]", "[[Sliding-window attention]]"]
layer-pattern: "alternating banded-window (128 tokens) and full attention, 18 layers of each"
positional-encoding: ["[[RoPE]]", "[[YaRN]]"]
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
experts: 128
active-experts: 4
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
data: "A text-only dataset of trillions of tokens with a focus on STEM, coding and general knowledge, filtered for harmful content, with a knowledge cutoff of June 2024."
# Post-training
post-training:
reasoning-mode: switchable
distilled-from:
review: draft
---

**gpt-oss-120b** is an autoregressive mixture-of-experts Transformer language model released by OpenAI with open weights, the larger of the two gpt-oss models: 36 blocks of width 2880, 116.83 billion parameters in all and 5.13 billion active for one token. Each block applies [[RMSNorm]] before its attention and its mixture-of-experts sub-block (pre-normalization), and its attention is [[Grouped-query attention]] with 64 query heads of dimension 64 and 8 key-value heads, alternating between a banded window of 128 tokens and full attention, with [[RoPE]] scaled by [[YaRN]] to extend the context length of the dense layers to 131,072 tokens. Each mixture-of-experts block holds 128 experts with a linear router that sends each token to its top 4 and weights their outputs by the softmax over the selected experts; the experts use a gated [[SwiGLU]] activation, and their weights are stored in MXFP4, 4.25 bits per parameter. The tokenizer is the o200k_harmony byte-pair encoding with 201,088 tokens. The model was post-trained with chain-of-thought reinforcement learning and supports three reasoning levels, low, medium and high, set in the system prompt.

```quote
The gpt-oss models are autoregressive Mixture-of-Experts (MoE) transformers [1, 2, 3, 4] that build upon the GPT-2 and GPT-3 architectures. We are releasing two model sizes: gpt-oss-120b, which consists of 36 layers (116.8B total parameters and 5.1B “active” parameters per token per forward pass), and gpt-oss-20b with 24 layers (20.9B total and 3.6B active parameters). Table 1 shows a full breakdown of the parameter counts.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, at the address in `config`. It agrees with the report on the 36 layers, the width of 2880, the 64 query heads of dimension 64, the 8 key-value heads, the 128 experts with 4 active, the vocabulary of 201,088 and the context length of 131,072, and it gives the feed-forward width of 2880, which the report does not state, and untied input and output embeddings.
- The configuration's `layer_types` alternates `sliding_attention` and `full_attention` over the 36 layers, 18 of each, with `sliding_window` 128; it gives `rope_theta` 150000 and a `rope_scaling` of type `yarn` with factor 32 and `original_max_position_embeddings` 4096.
- The report calls the model 116.8B parameters and Table 1 gives 116.83B; the entry uses the table's number. The name "120b" is a rounded name, which the report says it uses for simplicity.
- The report gives no optimizer, learning-rate schedule, batch size, training precision or exact number of training tokens, so those properties are left empty. The MXFP4 quantization is of the mixture-of-experts weights, applied in post-training, and is not the precision of pretraining.
- The report names the residual stream of width 2880 but describes no block connection in words; the entry links [[Residual connection]], the connection of the GPT-2 and GPT-3 architectures that the report says the models build on.
- The report says that each mixture-of-experts block has 128 experts and a router, and names no shared expert; the entry leaves `shared-experts` empty rather than read a zero into a report that does not state one.
- The report describes the router as a standard linear projection with the top 4 experts selected and the softmax taken over the selected experts. The wiki has no entry of the routing family for that mechanism, so `routing` is left empty.
- The post-training is described as chain-of-thought reinforcement learning "similar" to that of [[OpenAI o3]], and no algorithm of the rl-algorithm family is named; `post-training` is therefore left empty.
