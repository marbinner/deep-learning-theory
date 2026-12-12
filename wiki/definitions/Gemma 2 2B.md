---
type: definition
kind: object
family: trained-model
summary: "Google DeepMind's smallest Gemma 2 model, a 2-billion-parameter open-weight decoder-only language model of 2024, trained by knowledge distillation on 2 trillion tokens."
axis: architecture
source: "[[gemma2024gemma2]]"
locator: "Abstract; Sections 2, 3.1, 3.3 and 4; Tables 1, 2 and 3"
# Release
developer: "Google DeepMind"
released: "2024-07"
open-weights: yes
license: "Gemma"
modalities: text
config: https://huggingface.co/google/gemma-2-2b/raw/main/config.json
# Size
parameters: 2614341888
active-parameters:
layers: 26
width: 2304
ffn-width: 9216
head-dimension: 256
attention-heads: 8
key-value-heads: 4
vocabulary: 256000
context-length: 8192
tied-embeddings: yes
# Attention
token-mixer: ["[[Grouped-query attention]]", "[[Sliding-window attention]]"]
layer-pattern: "1 local : 1 global"
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[GeGLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: [pre, post]
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 2000000000000
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction: no
data: "Primarily-English web documents, code and science articles; the data mixture was chosen through ablations."
# Post-training
post-training: "[[Reinforcement learning from human feedback]]"
reasoning-mode:
distilled-from:
review: draft
---

**Gemma 2 2B** is the smallest decoder-only Transformer of the Gemma 2 family of Google DeepMind, released with open weights under the Gemma licence and trained by knowledge distillation, instead of next-token prediction, on 2 trillion tokens of primarily-English text; its instruction-tuned variant reached Elo 1126 on the LMSYS Chatbot Arena, the row `gemma-2-2b-it` of the report's Table 14, which the report's Section 6.2 calls Gemma 2.6B. It has 26 blocks of width 2304, each with [[Grouped-query attention]]: 8 query heads and 4 key and value heads of width 256. The token mixers alternate between local [[Sliding-window attention|sliding-window attention]] over 4096 tokens and global attention over the full 8192-token context in every other layer, and the logits of every attention layer and of the final layer are soft-capped,

$$g \leftarrow c\,\tanh(g / c),$$

with $g$ the logits before they are capped, $c = 50.0$ in the attention layers and $c = 30.0$ in the final layer. Each block also holds a feed-forward block of width 9216 with the [[GeGLU]] activation, and the input and output of every sub-layer are normalized by [[RMSNorm]], before and after it, on top of the [[Residual connection|residual connections]] between blocks; positions are encoded by [[RoPE]]. The input embedding and the output layer share their weights, over a vocabulary of 256,000 tokens inherited from Gemini, and the model is made for a context of 8192 tokens. The instruction-tuned variant is post-trained by supervised fine-tuning, then [[Reinforcement learning from human feedback|RLHF]], then averaging of the models that the pipeline produced.

> [!notation]
> - $g$ — the logits of an attention layer or of the final layer, before they are capped.
> - $c$ — the soft-cap: the bound on the logits, $50.0$ in the attention layers and $30.0$ in the final layer. The source writes `soft_cap`.

```quote
In this work, we introduce Gemma 2, a new addition to the Gemma family of lightweight, state-of-the-art open models, ranging in scale from 2 billion to 27 billion parameters. In this new version, we apply several known technical modifications to the Transformer architecture, such as interleaving local-global attentions (Beltagy et al., 2020a) and group-query attention (Ainslie et al., 2023). We also train the 2B and 9B models with knowledge distillation (Hinton et al., 2015) instead of next token prediction. [...] We train Gemma 2 27B on 13 trillion tokens of primarily-English data, the 9B model on 8 trillion tokens, and the 2B on 2 trillion tokens. [...] For post-training, we fine-tune our pre-trained models into instruction-tuned models. First, we apply supervised fine-tuning (SFT) on a mix of text-only, English-only synthetic and human-generated prompt-response pairs. We then apply RLHF on top of these models with the reward model trained on labelled English-only preference data and the policy based on the same prompts as the SFT phase. Finally, we average the models obtained after each phase to improve their overall performance.
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights, which the entry links to under `config`; the repository on Hugging Face is gated behind a licence acceptance, so the file was read from the ungated copy that the repository `unsloth/gemma-2-2b` carries. Its keys give `num_hidden_layers` 26, `hidden_size` 2304, `intermediate_size` 9216, `head_dim` 256, `num_attention_heads` 8, `num_key_value_heads` 4, `vocab_size` 256000, `max_position_embeddings` 8192, `sliding_window` 4096, `rope_theta` 10000, `attn_logit_softcapping` 50.0 and `final_logit_softcapping` 30.0.
- The configuration and Table 1 of the report disagree on the feed-forward width: Table 1 gives 18432, which is twice the `intermediate_size` of the released weights, and the entry follows the weights, whose two branches of the gated feed-forward block are of width 9216 each. The report's parameter table agrees with that width: its 2,024,517,888 non-embedding parameters are 26 blocks of 77,865,984 parameters plus the final norm, where each block holds four attention projections, two of 2304 by 2048 and two of 2304 by 1024, two feed-forward branches of 9216 by 2304 and the projection back, and four norms.
- The report gives the parameter counts of the three models in a table: 590,118,912 embedding and 2,024,517,888 non-embedding parameters for the 2B model, 2,614,636,800 in all. The released weights hold 2,614,341,888, which the entry gives under `parameters`. The difference of 294,912 is the embedding matrix: the report's counts use the 256,128-entry vocabulary of Table 1 (590,118,912 = 256,128 × 2,304), the released weights the 256,000-entry vocabulary (589,824,000 = 256,000 × 2,304), and 294,912 = 128 × 2,304; every other parameter agrees between the two sources. The count also agrees with the tied embeddings of Table 1, since a second embedding matrix would add 589,824,000.
- The report gives the head size as 256 in Table 1 and GQA with num_groups = 2; the configuration's `head_dim` is 256, its 8 query heads and 4 key and value heads are those of Table 1, and the 8 query heads of head size 256 give a query projection of 2048 columns over the width of 2304, so the query projection of a layer is narrower than the residual stream.
- The vocabulary of 256,000 is the `vocab_size` of the configuration and the size of the embedding matrix of the released weights; the report says the vocabulary is inherited from the large Gemini vocabulary of 256k entries, and gives 256,128 in Table 1.
- The 2B model is one of the two models of the family trained by knowledge distillation: the report trains the 2B and the 9B from a larger teacher and does not name the 2B model's teacher or its size, naming only the target distillation from the 27B to the 9B, and it trains them on more than 50 times the compute-optimal number of tokens, while the 27B model is released trained from scratch. The distillation objective is the cross-entropy between the teacher's and the student's next-token distributions, in place of the one-hot target; the entry leaves `distilled-from` empty, since no entry of the family names the 2B model's teacher, and leaves `multi-token-prediction` at `no`, the report's distillation objective replacing the one-hot next-token target at each position with the teacher's next-token distribution and the report saying nothing of a multi-token objective. Its ablations train a 2B model by distillation from a 7B model, to keep a ratio similar to the target distillation.
- The sliding window of 4096 tokens and the global span of 8192 tokens are those of the local and the global attention layers, which alternate in every other layer; the local layers attend to the 4096 most recent positions and the global layers to the whole context of 8192 tokens.
- The report gives no pretraining optimizer, learning-rate schedule, batch size or training precision for any of the models: Section 3 covers only the parts of pretraining that differ from Gemma 1, and the entry leaves those properties out, `precision` among them, because no source states the number formats of the training. The `torch_dtype` bfloat16 of the configuration copy that the entry read is the type of that copy, and the released weights of the official repository are stored in float32, its safetensors metadata reporting F32 for all 2,614,341,888 parameters; neither is a property of the training. The 2B model was trained on a 512-chip TPUv5e configuration.
- The licence, the modalities and the release are those of the model card of `google/gemma-2-2b` and the repository of `google/gemma-2-2b`, not of the report: the card gives the weights under the Gemma licence, the inputs as text and the outputs as English text, and the repository was created on 2024-07-16. The release month is 2024-07: Google's "Gemma releases" page (ai.google.dev/gemma/docs/releases, as captured by the Internet Archive on 2024-08-11) lists "Release of Gemma 2 in 2B size" under July 31, 2024, the day the report first appeared, while the 9B and 27B sizes were released on June 27, 2024. The card gives no release date, no architectural numbers and no optimizer.
- Neither the report nor the card describes a reasoning mode, so `reasoning-mode` is left empty; the report's post-training is supervised fine-tuning, RLHF and model averaging, and it states no reasoning phase.