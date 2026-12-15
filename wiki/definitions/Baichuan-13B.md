---
type: definition
kind: object
family: trained-model
summary: "Baichuan's open-weight 13-billion-parameter bilingual language model of July 2023, the successor of Baichuan-7B: a LLaMA-style Transformer with ALiBi position biases instead of rotary embeddings, pretrained on 1.4 trillion tokens."
axis: architecture
source: "[[Baichuan-13B model card]]"
locator: "Introduction; Model Details; Licenses"
# Release
developer: "Baichuan Intelligent Technology"
released: "2023-07"
open-weights: true
license: "Community License for Baichuan-13B Model, on top of Apache 2.0"
modalities: text
config: https://huggingface.co/baichuan-inc/Baichuan-13B-Base/raw/main/config.json
# Size
parameters: 13264901120
active-parameters:
layers: 40
width: 5120
ffn-width: 13696
head-dimension: 128
attention-heads: 40
key-value-heads: 40
vocabulary: 64000
context-length: 4096
tied-embeddings: false
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[ALiBi]]"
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
training-tokens: 1.4e12
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "High-quality corpora, Chinese and English; the individual datasets are not listed"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**Baichuan-13B** (Baichuan-13B) is Baichuan Intelligent Technology's open-weight, commercially usable bilingual language model of 13 billion parameters, the successor of Baichuan-7B, released in two versions — the pre-trained Baichuan-13B-Base and the aligned Baichuan-13B-Chat — in July 2023 and pretrained on 1.4 trillion tokens of high-quality corpora, which the release page counts as 40% more than LLaMA-13B was trained on. What is particular about it, as the release page states, is its position encoding: where Baichuan-7B uses rotary embeddings, Baichuan-13B uses [[ALiBi]], fixed per-head negative penalties proportional to query-key distance, which the page says has a smaller computation load than rotary embeddings and improves the inference speed by 31.6% over standard LLaMA-13B on an A100. Its architecture is that of the series (the Model Details table of [[Baichuan-13B model card]], with the numbers of the released weights from the configuration file): 40 Transformer blocks of width 5120, each holding [[Multi-head attention]] with 40 heads of dimension 128 and [[SwiGLU]] feed-forward blocks of width 13696, under pre-normalization with [[RMSNorm]], over a context of 4096 tokens and a 64000-token vocabulary. It supports Chinese and English, and int8 and int4 quantized versions were released beside the base and chat weights.

```quote
Baichuan-13B is an open-source, commercially available large-scale language model developed by Baichuan Intelligent Technology following [Baichuan-7B](https://github.com/baichuan-inc/baichuan-7B), containing 13 billion parameters. [...] Baichuan-13B further expands the number of parameters to 13 billion based on [Baichuan-7B](https://github.com/baichuan-inc/baichuan-7B), and has trained 1.4 trillion tokens on high-quality corpora, exceeding LLaMA-13B by 40%. It is currently the model with the most training data under the open source 13B size. It supports both Chinese and English, uses ALiBi positional encoding, and has a context window length of 4096.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released base weights, whose address is in `config`: `num_hidden_layers` 40, `hidden_size` 5120, `intermediate_size` 13696, `num_attention_heads` 40, `vocab_size` 64000, `model_max_length` 4096, `hidden_act` silu, `tie_word_embeddings` false. They agree with the Model Details table of the release page, which lists for Baichuan-13B the hidden dimension 5,120, 40 layers, 40 attention heads, a vocabulary of 64,000 and a maximum length of 4,096, with ALiBi as the position embedding. The configuration has no key for the dimension of one attention head; it is the width 5120 divided by the 40 heads, 128.
- `parameters` is the exact count of the release page's Model Details table, 13,264,901,120; no other source states it.
- `key-value-heads` is 40: the released implementation the configuration names holds one set of queries, keys and values per head, with no grouped-query attention, as the index of the released weights shows (`self_attn.W_pack` of three times the hidden size in every layer). The entry reads this the way the [[Baichuan 2 13B]] entry does for the report of the next series.
- `normalization` and `norm-placement` are read from the released implementation: the index of the released base weights names `input_layernorm` and `post_attention_layernorm` in every layer, one before each sublayer, so each sublayer takes a normalized input, and the implementation applies the RMSNorm of Zhang and Sennrich (2019), which computes only the variance of the input features.
- `qk-norm` is left empty: neither the release page nor the implementation normalizes the queries or the keys before their product, and no source states one. Every layer has the same token mixer, so `layer-pattern` is empty.
- `training-tokens` is the 1.4 trillion tokens of the release page's Model Details table and of its Introduction, "40% more than LLaMA-13B". `data` is all the page discloses: "high-quality corpora" supporting Chinese and English; the individual datasets are not listed.
- `optimizer`, `schedule`, `batch-size`, `precision` and `multi-token-prediction` are left empty: the release page states no pre-training settings, and its model card's training section points back to the repository, which lists none. The configuration's `torch_dtype` of bfloat16 is the storage format of the released weights and not a statement about the precision of training, as the [[AFM-4.5B]] entry reads the same property.
- `post-training` is left empty: the release page describes Baichuan-13B-Chat as the aligned version of the series, with strong dialogue capabilities, but names no method of alignment; the report of the next series, [[yang2023baichuan]], describes the alignment of Baichuan 2, not of this model. `reasoning-mode` is left empty: the page says nothing about a reasoning mode. `distilled-from` is left empty: no source names a model whose outputs the model was trained on.
- `released: "2023-07"` is the date of the first upload of the base weights, 2023-07-08, in the commit history of the Hugging Face repository of the base weights; the release page itself carries no release date, and its Update section dates the updated weights of the aligned model to 2023-08-01.
- `license`: the release page states that the source code is under Apache 2.0 and that community use of the model follows the Community License for Baichuan-13B Model; commercial use of the model or its derivatives needs written authorization applied for by email.
- The tokenizer is byte-pair encoding from SentencePiece with a vocabulary of 64,000, the same as Baichuan-7B's (the Model Details table); the release page names no tokenizer details of its own. The Baichuan 2 report records the vocabulary growing to 125,696 in the next series ([[Baichuan 2 13B]]).
- The report of the next series confirms the position encoding of this model from the other side: Baichuan 2 applies ALiBi to its 13B model "consistent with Baichuan 1" ([[yang2023baichuan]]).