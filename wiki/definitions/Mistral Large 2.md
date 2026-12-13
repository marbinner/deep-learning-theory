---
type: definition
kind: object
family: trained-model
summary: "Mistral AI's dense 123-billion-parameter language model of July 2024, with grouped-query attention, a 128k-token context and weights under the Mistral Research License."
aliases: ["Mistral-Large-Instruct-2407", "mistral-large-2407"]
axis: architecture
source: "[[Mistral Large 2 model card]]"
locator: "The opening paragraph and Key features; the configuration files of the released weights"
# Release
developer: Mistral AI
released: "2024-07-24"
open-weights: true
license: "Mistral Research License"
modalities: text
config: https://huggingface.co/mistralai/Mistral-Large-Instruct-2407/raw/main/config.json
# Size
parameters: 122610069504
active-parameters:
layers: 88
width: 12288
ffn-width: 28672
head-dimension: 128
attention-heads: 96
key-value-heads: 8
vocabulary: 32768
context-length: 131072
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[SiLU]]"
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
data: "A large proportion of code and of multilingual data"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Mistral Large 2** is Mistral AI's dense Transformer language model of 24 July 2024, released with the weights of its instruction-tuned checkpoint under the Mistral Research License. Its 88 blocks have a width of 12,288 and use [[Grouped-query attention]] with 96 query heads and 8 key and value heads of dimension 128, so that twelve query heads share each key and value head; each block holds a feed-forward network of width 28,672 whose gate carries the [[SiLU]] activation, [[RMSNorm]] stands before each of the block's two sublayers, and the position of a token enters through [[RoPE|rotary position embeddings]] with a base frequency of 1,000,000. The input and output embeddings are untied over a vocabulary of 32,768 tokens, no layer restricts attention to a window and no layer is a mixture of experts, and the model is made for sequences of up to 131,072 tokens. The model card states 123 billion parameters, which is the exact 122,610,069,504 of the released weights. Mistral AI describes it as designed for single-node inference at large throughput, trained on a large proportion of code and of multilingual data, and reporting 84.0% on MMLU for the pretrained version.

```quote
Mistral-Large-Instruct-2407 is an advanced dense Large Language Model (LLM) of 123B parameters with state-of-the-art reasoning, knowledge and coding capabilities. [...] Large Context: A large 128k context window.
```

## Remarks

- No technical report of Mistral Large 2 is on arXiv. The sources are the model card of the released instruct weights, which this entry names in `source`, and the release announcement of 24 July 2024 ([[Mistral Large 2 announcement]]), both cited by their addresses. The announcement gives the parameter count, the context window, the licence, the languages, the data and the benchmark scores, and no architectural number; the numbers of the architecture are those of the configuration files of the released weights.
- The repository of the weights is gated: its files are served only to a reader who accepts the Mistral Research License. The numbers above are those of its `config.json` and `params.json`, read from copies of the same released weights published under other accounts. They are the repository's own files: the Hugging Face API gives 598 bytes and the content id `38970e7153` for its `config.json`, and 243 bytes and the content id `2caac8ac45` for its `params.json`, and these are the sizes and content ids of the two files read.
- The card and the announcement give the size as 123 billion parameters. The entry takes the exact 122,610,069,504, which is the number of parameters that Hugging Face reports for the BF16 safetensors of the repository and the sum of the tensors that the configuration describes: an embedding and an untied output layer of $32768 \times 12288$ each, and 88 blocks of $150994944$ in the query projection, $12582912$ in each of the key and value projections, $150994944$ in the output projection, three feed-forward projections of $352321536$ and two normalization vectors of $12288$, and a final normalization vector of $12288$ (`model.norm.weight`).
- The configuration has no key for the head dimension. Its width of 12,288 over 96 query heads gives 128, which is the `head_dim` of `params.json`.
- The context length is the `max_position_embeddings` of 131,072, which is the "128k context window" of the card and the announcement. The `sliding_window` of the configuration is null, and no layer restricts attention to a window, unlike [[Mistral 7B]].
- The 96 query heads and 8 key and value heads of dimension 128 make the attention [[Grouped-query attention]], in which twelve query heads share each key and value head. Neither the card nor the announcement names the attention; the counts are the configuration's.
- The configuration gives `hidden_act` as `silu`, and the index of the weights names the three projections `gate_proj`, `up_proj` and `down_proj` of a gated feed-forward block. The entry names the activation that the configuration gives, the [[SiLU]] on the gate of that block, and not a gated unit of its own.
- The configuration's `rms_norm_eps` and the index of the weights, which names `input_layernorm` and `post_attention_layernorm` in every block and `model.norm` at the end, place [[RMSNorm]] before each of the two sublayers, so `norm-placement` is `pre`. The index names no normalization of queries or keys, and no source states one, so `qk-norm` is empty. No source states the residual connections, so `connection` is empty.
- The model has one dense feed-forward block per layer and no mixture of experts: the index names no expert tensor, and the configuration no expert count. `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are empty, and `active-parameters` is empty rather than repeat `parameters`.
- All 88 blocks are alike and no layer restricts attention to a window, so `layer-pattern` is empty; the position of a token enters through [[RoPE]], whose base frequency the configuration's `rope_theta` gives as 1,000,000.
- The announcement gives the data as "a very large proportion of code" and "a large proportion of multilingual data"; that is all that either source states of the pretraining data.
- No source states the number of training tokens, the optimizer, the learning-rate schedule, the batch size, the training precision, or whether the model is trained to predict more than the next token. The configuration's `torch_dtype` of `bfloat16` is the format of the released weights and not of training, so `precision` is empty.
- The released checkpoint is instruction-tuned, but the catalogue has no entry in the `rl-algorithm` or `loss` families for supervised fine-tuning, so `post-training` is empty; no source states a reasoning mode, so `reasoning-mode` is empty too, and nothing is said of a model it was distilled from.
- This entry is the release of 24 July 2024, which the announcement calls version 24.07 and `mistral-large-2407`.
