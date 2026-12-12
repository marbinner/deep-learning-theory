---
type: definition
kind: object
family: trained-model
summary: "Mistral AI and NVIDIA's 12-billion-parameter open-weight language model of July 2024, with grouped-query attention, a 131,072-token context and the Tekken tokenizer."
aliases: ["Mistral-Nemo", "Mistral-Nemo-Base-2407"]
axis: architecture
source: "[[Mistral NeMo announcement]]"
locator: "The announcement of 18 July 2024, its opening paragraphs and its section on Tekken; the model card and the configuration of the released weights"
# Release
developer: Mistral AI and NVIDIA
released: "2024-07-18"
open-weights: true
license: Apache 2.0
modalities: text
config: https://huggingface.co/mistralai/Mistral-Nemo-Base-2407/raw/main/config.json
# Size
parameters: 12.2477824e9
active-parameters:
layers: 40
width: 5120
ffn-width: 14336
head-dimension: 128
attention-heads: 32
key-value-heads: 8
vocabulary: 131072
context-length: 131072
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
connection:
# Pretraining
training-tokens:
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "A large proportion of multilingual and code data"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Mistral NeMo 12B** is an open-weight decoder-only Transformer language model of 12 billion parameters that Mistral AI built with NVIDIA and released on 18 July 2024, with an instruction-tuned checkpoint beside the base checkpoint, under the Apache 2.0 licence. It follows the standard Mistral architecture and is a drop-in replacement for [[Mistral 7B]]: 40 blocks of width 5120 with [[RMSNorm]] before each of their two sublayers, [[Grouped-query attention]] with 32 query heads and 8 key and value heads of dimension 128, [[RoPE|rotary position embeddings]] with a base frequency of 1,000,000, a gated feed-forward block of width 14,336 whose activation is [[SwiGLU]], and untied input and output embeddings over a vocabulary of 131,072 tokens, at a context of 131,072 tokens. What is particular to it is its tokenizer Tekken, based on Tiktoken and trained on more than 100 languages, which the announcement reports as about 30% more efficient than the SentencePiece tokenizer of earlier Mistral models at compressing source code, Chinese, Italian, French, German, Spanish and Russian, and its training with quantisation awareness, which the announcement says enables FP8 inference without any loss of performance. It was trained on a large proportion of multilingual and code data and is described as particularly strong in eleven languages, and an advanced fine-tuning and alignment phase produced the instruction-tuned checkpoint.

```quote
Today, we are excited to release Mistral NeMo, a 12B model built in collaboration with NVIDIA. Mistral NeMo offers a large context window of up to 128k tokens. Its reasoning, world knowledge, and coding accuracy are state-of-the-art in its size category. As it relies on standard architecture, Mistral NeMo is easy to use and a drop-in replacement in any system using Mistral 7B. [...] We have released pre-trained base and instruction-tuned checkpoints checkpoints under the Apache 2.0 license to promote adoption for researchers and enterprises. Mistral NeMo was trained with quantisation awareness, enabling FP8 inference without any performance loss.
```

## Remarks

- No technical report of Mistral NeMo is on arXiv; the announcement of 18 July 2024, the model card of the base checkpoint ([[Mistral NeMo base model card]]) and the configuration file of the released weights are the sources. The numbers of the architecture are those of the configuration, which describes the released weights; `params.json` of the same repository agrees with it on every field. The announcement gives no architectural number.
- The model card gives the hidden dimension as 14,436, and the configuration and `params.json` give 14,336; this entry follows the configuration. The card's 2^17 vocabulary and theta of 1M agree with the configuration's 131,072 and 1,000,000.
- The parameter count 12,247,782,400 is the one that Hugging Face reports for the BF16 safetensors of the repository; the announcement and the card give it only as "12B".
- The release date is that of the announcement, dated July 18, 2024; the repository of the base weights was created on 2024-07-18. The licence is the Apache 2.0 that the announcement and the card both state.
- The context length is the configuration's `max_position_embeddings` of 131,072, which is the "up to 128k tokens" of the announcement and the "128k context window" of the card. Unlike [[Mistral 7B]], the configuration's `sliding_window` is null and neither source states a sliding window, so `token-mixer` names only the grouped-query attention.
- The 32 query heads and 8 key and value heads of dimension 128 make the attention [[Grouped-query attention]], in which four query heads share each key and value head. No source states a normalization of queries and keys, so `qk-norm` is empty.
- The card states the activation as SwiGLU, and the published index of the weights names the three projections `gate_proj`, `up_proj` and `down_proj` of a gated feed-forward block; the configuration's `hidden_act` of `silu` is the activation of the gate. The entry names the gated unit, as the card does.
- The configuration's `rms_norm_eps` and the index of the weights, which names `input_layernorm` and `post_attention_layernorm` in every layer and `model.norm` at the end, place [[RMSNorm]] before each of the two sublayers, and `norm-placement` is `pre`. No source states the residual connections, so `connection` is empty; the card's "standard architecture" and the announcement's "drop-in replacement" name no connection.
- The model has one dense feed-forward block per layer and no mixture of experts, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are empty, and `active-parameters` is empty rather than repeat `parameters`.
- No source states the number of training tokens, the optimizer, the learning-rate schedule, the batch size or the training precision, or whether the model is trained to predict more than the next token. The announcement's "trained with quantisation awareness" is about the quantisation of the weights for FP8 inference and does not state the number format of training, so `precision` is empty.
- This entry is the pre-trained base checkpoint; the instruction-tuned checkpoint is a separate release, so `post-training` is empty, and so are `reasoning-mode` and `distilled-from`.
- `data` records what the card states, a large proportion of multilingual and code data; the announcement names no further pretraining data and gives the eleven languages as those the model is particularly strong in.
- The quotation keeps the duplicated word of the announcement, "checkpoints checkpoints", as the page has it.
- NVIDIA's report on compressing this model, which starts from the same released base weights, gives its hidden dimension as 5120 and its feed-forward width as 14336, and states that the pretraining data of the model is proprietary and not available to its authors ([[nvidia2024minitron]], Sections 3.1 and 3.3).
