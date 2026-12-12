---
type: definition
kind: object
family: trained-model
summary: "Mistral AI's 8-billion-parameter dense Transformer language model of October 2024, with interleaved sliding-window and full attention, a 128k-token context and the instruct weights released under the Mistral Research License."
aliases: ["Ministral-8B-Instruct-2410", "Ministral Instruct"]
axis: architecture
source: "[[Ministral 8B Instruct model card]]"
locator: "Ministral 8B Architecture table and Key features"
# Release
developer: Mistral AI
released: "2024-10-16"
open-weights: yes
license: "Mistral Research License"
modalities: [text]
config: https://huggingface.co/mistralai/Ministral-8B-Instruct-2410/raw/main/config.json
# Size
parameters: 8019808256
active-parameters:
layers: 36
width: 4096
ffn-width: 12288
head-dimension: 128
attention-heads: 32
key-value-heads: 8
vocabulary: 131072
context-length: 131072
tied-embeddings: no
# Attention
token-mixer: ["[[Sliding-window attention]]", "[[Grouped-query attention]]"]
layer-pattern: "1 full attention : 3 sliding-window, window 32768"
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
data: "A large proportion of multilingual and code data (model card, Key features)."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Ministral 8B** is a dense 8-billion-parameter Transformer language model of Mistral AI, released on 16 October 2024 in an instruction-tuned checkpoint whose weights are under the Mistral Research License, with a 128k-token context window trained with interleaved sliding-window attention. Its 36 blocks have a width of 4096 and hold a gated feed-forward block of width 12,288 with the [[SiLU]] activation; every block uses [[Grouped-query attention]] with 32 query heads and 8 key and value heads of dimension 128, and [[RMSNorm]] before each of its two sublayers. The attention pattern is the card's "Ragged (128k,32k,32k,32k)", the configuration's `layer_types` alternating one full-attention block with three [[Sliding-window attention|sliding-window attention]] blocks; positions enter through [[RoPE|rotary position embeddings]], and the input and output embeddings are untied over a vocabulary of 131,072 tokens. The card says that the model was trained on a large proportion of multilingual and code data and supports function calling, and it gives no pretraining data, no number of training tokens and no optimizer, schedule or batch size.

```quote
## Ministral 8B Key features
- Released under the **Mistral Research License**, reach out to us for a commercial license
- Trained with a **128k context window** with **interleaved sliding-window attention**
- Trained on a large proportion of **multilingual and code data**
- Supports **function calling**
- Vocabulary size of **131k**, using the **V3-Tekken** tokenizer
```

## Remarks

- The numbers of the architecture are those of the model card's architecture table and of the configuration file of the released weights, `config.json`, which the two agree with: 36 layers, a width of 4096 (`hidden_size`), a feed-forward width of 12,288 (`intermediate_size`), 32 query heads (`num_attention_heads`), 8 key and value heads (`num_key_value_heads`), a head dimension of 128, a vocabulary of 131,072 tokens (`vocab_size`) and untied input and output embeddings (`tie_word_embeddings` false). The card gives 8,019,808,256 parameters, which is what `parameters` records.
- The attention pattern is the card's "Ragged (128k,32k,32k,32k)" with the configuration's `layer_types`: the first of the four groups of nine layers is full attention and the other three are sliding-window, in the pattern 1 full : 3 sliding. The two configurations give the window in two ways and the entry takes the larger reading: the native `params.json` gives the window as the list `[null, 32768, 32768, 32768]` over the four groups and the context as `max_position_embeddings` 131,072, while `config.json` sets `sliding_window` to 32768 for all layers and `max_position_embeddings` to 32,768, a length that vLLM caps at 32k: the card notes that vLLM is capped at 32k context size, and the announcement that 32k is what vLLM supports now. On the card's sentence that the model was trained with a 128k context window the entry reads the 128k as the context and the four numbers as the windows of the four layer groups, the first of them the whole context.
- The 32 query heads and 8 key and value heads make the attention [[Grouped-query attention]], in which four query heads share each key and value head. The configuration names the positional encoding by its `rope_theta` of 100,000,000 and the normalization by `rms_norm_eps`, and sets `hidden_act` to `silu`; the published index of the weights names `input_layernorm` and `post_attention_layernorm` in every layer, one before each sublayer, and the three projections `gate_proj`, `up_proj` and `down_proj` of a gated feed-forward block. The entry names the activation that the configuration gives, the [[SiLU]] on the gate of that block, and not a gated unit of its own.
- The index of the weights names no normalization of queries or keys, and no source states one, so `qk-norm` is empty. The card and the configuration name no residual connection, so `connection` is empty too; the weight names `input_layernorm` and `post_attention_layernorm` and the three projections suggest the block of [[Mistral 7B]], which adds each sublayer's output to its input, but that is the entry's reading and not a statement of either source.
- The model is dense: it has no routed experts, and every parameter acts on every token. The entry therefore leaves `active-parameters` and the mixture-of-experts properties empty rather than repeat `parameters`.
- The release date 16 October 2024 is that of the announcement [[Ministraux announcement|Un Ministral, des Ministraux]], which says the models are available that day; the repository of the weights was created on 15 October 2024. The licence is the Mistral Research License, the text at the address the card's front matter links to (MRL 0.1), that the card names for the Instruct weights; the announcement lists both the Mistral Commercial License and the Mistral Research License for Ministral 8B and says that the weights of the Instruct model are available for research use, and it states no licence for the base weights, which are not released here.
- The model card gives no pretraining data beyond "a large proportion of multilingual and code data", no number of training tokens, no optimizer, no learning-rate schedule, no batch size and no precision of training, so those properties are empty. The configuration's `torch_dtype` of `bfloat16` is the format of the released weights, not of training.
- The card calls the checkpoint instruct fine-tuned and names no post-training method, and the catalogue has no entry in the `rl-algorithm` or `loss` families for supervised fine-tuning, so `post-training` is left empty. The model has no reasoning mode that can be switched on and off, so `reasoning-mode` is empty; the card gives no distillation.
