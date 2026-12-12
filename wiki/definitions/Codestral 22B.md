---
type: definition
kind: object
family: trained-model
summary: "Mistral AI's 22-billion-parameter open-weight code model of May 2024, trained on 80+ programming languages, with a 32k-token context and fill-in-the-middle, released under the MNPL licence."
aliases: ["Codestral-22B-v0.1"]
axis: architecture
source: "[[Codestral announcement]]"
locator: "The announcement of 29 May 2024 and the model card; the configuration files of the released weights"
# Release
developer: Mistral AI
released: "2024-05-29"
open-weights: true
license: MNPL-0.1
modalities: [text]
config: https://huggingface.co/mistralai/Codestral-22B-v0.1/raw/main/params.json
# Size
parameters: 2.2247282688e10
active-parameters:
layers: 56
width: 6144
ffn-width: 16384
head-dimension: 128
attention-heads: 48
key-value-heads: 8
vocabulary: 32768
context-length: 32768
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
norm-placement:
connection:
# Pretraining
training-tokens:
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "A diverse dataset of 80+ programming languages, including Python, Java, C, C++, JavaScript and Bash"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Codestral 22B** is Mistral AI's first code model, a 22-billion-parameter open-weight generative language model announced on 29 May 2024 and trained on a diverse dataset of 80+ programming languages, which completes coding functions, writes tests and completes partial code through a fill-in-the-middle mechanism. Its architecture, from the configuration files of the released weights, is a decoder stack of 56 blocks of width 6144 with [[Grouped-query attention]], 48 query heads and 8 key and value heads of dimension 128, [[RoPE|rotary position embeddings]] with a base frequency of 1,000,000 and a context of 32,768 tokens; each block holds [[RMSNorm]] before its sublayers, a feed-forward block of width 16,384 with three projections gated by the [[SiLU]] activation, and the input and output embeddings are untied over a vocabulary of 32,768 tokens. The announcement states the 22B size, the 32k-token context, the training languages, the fill-in-the-middle mechanism and the MNPL licence, and gives no number of layers, no width, no head count, no training tokens, no optimizer and no post-training recipe; the numbers of the architecture are therefore those of the configuration.

```quote
We introduce Codestral, our first-ever code model. Codestral is an open-weight generative AI model explicitly designed for code generation tasks. [...] Codestral is trained on a diverse dataset of 80+ programming languages, including the most popular ones, such as Python, Java, C, C++, JavaScript, and Bash. [...] Codestral saves developers time and effort: it can complete coding functions, write tests, and complete any partial code using a fill-in-the-middle mechanism. [...] Codestral is a 22B open-weight model licensed under the new Mistral AI Non-Production License, which means that you can use it for research and testing purposes.
```

## Remarks

- The architectural numbers are those of the configuration files of the released weights, `params.json` and `config.json`, which the repository publishes side by side and which agree: 56 layers, a width of 6144, a feed-forward width of 16384, 48 query heads, 8 key and value heads, a head dimension of 128, a vocabulary of 32768, a context of 32768 tokens and `rope_theta` of 1,000,000.
- The announcement gives the 22B size and the 32k-token context; the configuration's `max_position_embeddings` is 32768, which is the 32k the announcement states.
- The 48 query heads and 8 key and value heads make the attention [[Grouped-query attention]], in which six query heads share each key and value head. The announcement and the card name no token mixer; the configuration's `sliding_window` is null, so the entry records no sliding window.
- The announcement states no positional encoding; the configuration names rotary position embeddings by `rope_theta` of 1,000,000 and sets `hidden_act` to `silu` and `rms_norm_eps`, and the published index of the weights names `input_layernorm` and `post_attention_layernorm` in every layer, one before each sublayer, and the three projections `gate_proj`, `up_proj` and `down_proj` of a gated feed-forward block. The entry names the activation that the configuration gives, the SiLU on the gate of that block, as the [[Mistral 7B]] entry does.
- The parameter count 22,247,282,688 is the count of the BF16 safetensors that Hugging Face reports for the repository; the announcement and the card give it only as "22B".
- The licence is the `MNLP-0.1` of [[Codestral 22B model card]], the Mistral AI Non-Production License, which the announcement states permits research and testing, with commercial licenses available on demand.
- The release date 29 May 2024 is that of the announcement, dated May 29, 2024, and of the repository, which was created on 2024-05-29; the card's usage examples load the weights from a folder named `codestral-22B-240529`.
- The announcement and the card state no experts and no routing, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are empty, and `active-parameters` is empty rather than repeat `parameters`; the single feed-forward width of the configuration is one dense block per layer, and `dense-layers` is left empty with it.
- The announcement and the card name no token mixer of its own beyond the grouped-query attention, state no placement of the normalization beyond the two layernorms of each layer in the index, and state no residual connections; `layer-pattern`, `norm-placement` and `connection` are therefore empty. The index names no normalization of queries or keys, and no source states one, so `qk-norm` is empty.
- No source states the number of training tokens, the optimizer, the schedule, the batch size, the precision of training or any post-training recipe, so those properties are empty. The configuration's `torch_dtype` of `bfloat16` is the format of the released weights, not of training. The `data` property records what the announcement and the card state of the pretraining data: a diverse dataset of 80+ programming languages, including the most popular ones.
