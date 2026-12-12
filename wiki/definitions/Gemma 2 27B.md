---
type: definition
kind: object
family: trained-model
summary: "Google DeepMind's 27-billion-parameter open-weight decoder-only language model of June 2024, trained from scratch on 13T tokens, with grouped-query attention and alternating local and global attention."
axis: architecture
source: "[[gemma2024gemma2]]"
locator: "Sections 2, 3.1 and 4; Table 1"
# Release
developer: "Google DeepMind"
released: "2024-06"
open-weights: yes
license: "Gemma"
modalities: text
config: https://huggingface.co/google/gemma-2-27b/raw/main/config.json
# Size
parameters: 27227128320
active-parameters:
layers: 46
width: 4608
ffn-width: 36864
head-dimension: 128
attention-heads: 32
key-value-heads: 16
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
training-tokens: 13000000000000
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction: no
data: "Primarily-English web documents, code and science articles; the data mixture was chosen through ablations."
# Post-training
post-training: "[[Reinforcement learning from human feedback]]"
reasoning-mode: none
distilled-from:
review: draft
---

**Gemma 2 27B** is the 27-billion-parameter decoder-only Transformer of the Gemma 2 family of Google DeepMind, released with open weights under the Gemma licence and trained from scratch, without the knowledge distillation the family's 2B and 9B models use, on 13 trillion tokens of primarily-English text. It has 46 blocks of width 4608, each with [[Grouped-query attention]]: 32 query heads and 16 key and value heads of width 128. The token mixers alternate between local [[Sliding-window attention|sliding-window attention]] over 4096 tokens and global attention over the full 8192-token context in every other layer, and the logits of every attention layer and of the final layer are soft-capped,

$$g \leftarrow c\,\tanh(g / c),$$

with $g$ the logits before they are capped, $c = 50.0$ in the attention layers and $c = 30.0$ in the final layer. Each block also holds a feed-forward block of width 36864 with the [[GeGLU]] activation, and the input and output of every sub-layer are normalized by [[RMSNorm]], before and after it, on top of the [[Residual connection|residual connections]] between blocks; positions are encoded by [[RoPE]]. The input embedding and the output layer share their weights, over a vocabulary of 256,000 tokens inherited from Gemini.

> [!notation]
> - $g$ — the logits of an attention layer or of the final layer, before they are capped.
> - $c$ — the soft-cap: the bound on the logits, $50.0$ in the attention layers and $30.0$ in the final layer. The source writes `soft_cap`.

```quote
Along with the models trained with distillation, we also release a 27B model trained from scratch for this work. [...] We train Gemma 2 27B on 13 trillion tokens of primarily-English data [...] These tokens come from a variety of data sources, including web documents, code, and science articles. [...] For post-training, we fine-tune our pre-trained models into instruction-tuned models. First, we apply supervised fine-tuning (SFT) on a mix of text-only, English-only synthetic and human-generated prompt-response pairs. We then apply RLHF on top of these models with the reward model trained on labelled English-only preference data [...] Finally, we average the models obtained after each phase to improve their overall performance.
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights, which the entry links to under `config`; the files of the repository on Hugging Face are gated behind a licence acceptance, so the numbers were read from the header of the released weights and from an ungated mirror of the same configuration, which agrees with the weights on every one of them. The configuration and Table 1 of the report disagree on one number: Table 1 gives a feed-forward dim of 73728 for the 27B model, where its 2B and 9B columns give 8 times the model width (18432 = 8 × 2304, 28672 = 8 × 3584) and the released weights hold projections of 36864 × 4608; the entry follows the weights.
- The report gives the parameter counts of the three models in a table: 1,180,237,824 embedding and 26,047,480,320 non-embedding parameters for the 27B model, 27,227,718,144 in all. The released weights hold 27,227,128,320, which the entry gives under `parameters`. The difference of 589,824 is the embedding matrix: the report's counts use the 256,128-entry vocabulary of Table 1 (1,180,237,824 = 256,128 × 4,608), the released weights the 256,000-entry vocabulary (1,179,648,000 = 256,000 × 4,608), and 589,824 = 128 × 4,608; every other parameter agrees between the two sources.
- The report gives the head size as 128 in Table 1 and GQA with num_groups = 2; the released weights hold query projections of 4096 rows over the width of 4608 and key and value projections of 2048 rows, so 32 query heads and 16 key and value heads of width 128, as Table 1's head size of 128 also gives, and the entry follows the weights.
- The vocabulary of 256,000 is the `vocab_size` of the configuration and the size of the embedding matrix of the released weights; the report says the vocabulary is inherited from the large Gemini vocabulary of 256k entries, and gives 256,128 in Table 1.
- The sliding window of 4096 tokens and the global span of 8192 tokens are those of the local and the global attention layers, which alternate in every other layer; the local layers attend to the 4096 most recent positions and the global layers to the whole context of 8192 tokens.
- The 27B model is the only one of the family not trained with knowledge distillation: the report distills the 2B and [[Gemma 2 9B|9B]] models from a large teacher and releases the 27B model trained from scratch, and its ablations call the distillation from 27B to 9B the target distillation and name the 27B and 9B the final teacher and student sizes. Its post-training is the family's: supervised fine-tuning, then RLHF with a reward model an order of magnitude larger than the policy, then averaging of the models of the pipeline; the instruction-tuned version, Gemma 2 27B IT, is released separately and reached Elo 1218 on the LMSYS Chatbot Arena.
- The report gives no pretraining optimizer, learning-rate schedule, batch size or training precision; Section 3 covers only the parts of pretraining that differ from Gemma 1, and the entry leaves those properties out, `precision` among them: `precision` records the number formats of training, and no source states them. The only format the sources name is the `torch_dtype` bfloat16 of the ungated configuration mirror that the entry read, which is the type that copy is stored in; the released weights of the official repository are stored in float32, the safetensors metadata reporting F32 for all 27,227,128,320 parameters. Neither is a property of the training. The model was trained on a 6144-chip TPUv5p configuration.