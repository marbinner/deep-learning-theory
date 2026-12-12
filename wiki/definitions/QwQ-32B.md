---
type: definition
kind: object
family: trained-model
summary: "Alibaba's Qwen team's 32-billion-parameter dense reasoning language model of March 2025, post-trained from Qwen2.5-32B by scaled reinforcement learning and released with open weights as Qwen/QwQ-32B."
axis: architecture
source: "[[QwQ-32B announcement]]"
locator: "Introduction; the section Reinforcement Learning"
# Release
developer: Alibaba's Qwen team
released: "2025-03"
open-weights: true
license: Apache 2.0
modalities: text
config: https://huggingface.co/Qwen/QwQ-32B/raw/main/config.json
# Size
parameters: 32763876352
active-parameters:
layers: 64
width: 5120
ffn-width: 27648
head-dimension: 128
attention-heads: 40
key-value-heads: 8
vocabulary: 151669
context-length: 131072
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: ["[[RoPE]]", "[[YaRN]]"]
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
training-tokens: 1.8e13
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "The Qwen2.5 corpus of 18 trillion tokens: web-scale text filtered and scored by Qwen2-Instruct models and rebalanced across domains, with mathematics and code data from Qwen2.5-Math and Qwen2.5-Coder and synthetic data from Qwen2-72B-Instruct and Qwen2-Math-72B-Instruct"
# Post-training
post-training: "[[Reinforcement learning with verifiable rewards]]"
reasoning-mode: always
distilled-from:
review: draft
---

**QwQ-32B** is the reasoning model of Alibaba's Qwen team, a dense decoder-only language model of 32,763,876,352 parameters that is post-trained from Qwen2.5-32B by scaled reinforcement learning. Its 64 blocks of width 5,120 each hold [[Grouped-query attention]] with 40 query heads and 8 key and value heads of dimension 128, a feed-forward block of width 27,648 with the [[SwiGLU]] activation, and [[RMSNorm]] before each sub-block; positions enter through [[RoPE]] and are extended to 131,072 tokens with [[YaRN]], and the input and output embeddings are untied. What is particular to it is its post-training: from a cold-start checkpoint it is trained by reinforcement learning with outcome-based rewards, first on mathematics and coding with an accuracy verifier for mathematics and a code execution server for code, and then on general capabilities with a general reward model and rule-based verifiers, and the post reports performance comparable to DeepSeek-R1 with a 32-billion-parameter model.

```quote
Our research explores the scalability of Reinforcement Learning (RL) and its impact on enhancing the intelligence of large language models. We are excited to introduce QwQ-32B, a model with 32 billion parameters that achieves performance comparable to DeepSeek-R1, which boasts 671 billion parameters (with 37 billion activated). This remarkable outcome underscores the effectiveness of RL when applied to robust foundation models pretrained on extensive world knowledge. Furthermore, we have integrated agent-related capabilities into the reasoning model, enabling it to think critically while utilizing tools and adapting its reasoning based on environmental feedback.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, whose address is in `config`, which names the model `Qwen2ForCausalLM` and uses the keys `num_hidden_layers`, `hidden_size`, `intermediate_size`, `num_attention_heads`, `num_key_value_heads`, `vocab_size`, `max_position_embeddings`, `rope_theta` and `tie_word_embeddings`. It agrees with the [[QwQ-32B model card|model card]] on the 64 layers, the 40 query heads and 8 key and value heads and the 131,072-token context, and with the Qwen2.5 report, which describes the architecture of the dense models once ([[qwen2024qwen2]], Section 2), and it gives what the card does not: a hidden size of 5,120, a feed-forward width of 27,648 and a rotary base of 1,000,000. The card's 32.5 billion parameters are below the exact 32,763,876,352 (32.76 billion) of the next remark and are not a rounding of it.
- `parameters` is the exact number of weights in the released checkpoint, from the metadata of its safetensors: 65,527,752,704 bytes in bfloat16, two bytes for each of 32,763,876,352 parameters. The model card states 32.5 billion in all and 31.0 billion outside the embeddings, and the blog gives the model as one of 32 billion parameters.
- The head dimension of 128 is the width of 5,120 divided by the 40 query heads; the configuration has no `head_dim` key and the model card and the blog state no head dimension.
- `vocabulary` is the 151,669 tokens of the tokenizer of the released weights: the 151,643 regular tokens of the Qwen2.5 tokenizer, which the Qwen2.5 report gives (Section 2), and 26 added tokens with ids 151643 to 151668, which the tokenizer configuration lists, among them the four that QwQ adds for tool responses and the thinking block. The configuration's `vocab_size` of 152,064 is the number of rows of the padded embedding matrix and not the size of the tokenizer, as in the other Qwen2.5 entries.
- `context-length` is the 131,072 tokens that the model card gives. The configuration's `max_position_embeddings` is 40,960 and it has no `rope_scaling` key, so the default applies; the card instructs that YaRN be enabled for prompts longer than 8,192 tokens with a factor of 4 and an original maximum of 32,768 positions, four times which is the 131,072-token context, and that is why `positional-encoding` names [[YaRN]] beside [[RoPE]].
- `training-tokens` and `data` are those of the Qwen2.5-32B checkpoint, from which QwQ-32B is post-trained: the model card's `base_model` is Qwen/Qwen2.5-32B, and the Qwen2.5 report gives the series corpus of 18 trillion tokens, filtered and rebalanced and augmented with data from Qwen2.5-Math and Qwen2.5-Coder and synthetic data (Sections 3.1), without a per-model count. The blog says only that the model starts from a cold-start checkpoint.
- `norm-placement` is `pre` and `activation` is [[SwiGLU]] because the architecture is that of Qwen2.5-32B, which the Qwen2.5 report describes with SwiGLU and RMSNorm with pre-normalization (Section 2); the model card names the same components without saying where the normalization stands. `qk-norm` and `connection` are left empty: no source states a query-key normalization or separately names the residual connection.
- The model is dense: every block has one feed-forward block and no routed experts, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty, and `active-parameters` is left empty too, every parameter acting on every token.
- `post-training` names [[Reinforcement learning with verifiable rewards]]: the first stage rewards mathematics answers checked by an accuracy verifier and code checked by execution, which is a reward that a verifier computes and not a learned reward model. The blog names no reinforcement-learning algorithm and does not say whether a KL penalty or a clipping rule is used; the second stage's general reward model and rule-based verifiers are not named as any entry of the wiki, and the cold-start supervised fine-tuning has no entry in the families that `post-training` takes. `distilled-from` is empty: the model is post-trained from Qwen2.5-32B, not trained on the outputs of another model.
- `reasoning-mode` is `always`: the model card calls QwQ a reasoning model that thinks before it answers, instructs that every output begin with a thinking block, and reports no mode in which it answers without one.
- `released` is the month of the blog post, 6 March 2025; the record of the repository of the released weights on Hugging Face gives 5 March 2025, a day earlier, in the same month. The blog and the model card both give the Apache 2.0 licence.
- `optimizer`, `schedule`, `batch-size` and `precision` are left empty: no source gives them for the pretraining of Qwen2.5-32B or for the reinforcement learning of QwQ-32B, and the configuration gives the weights as bfloat16, which says nothing about the training.
