---
type: definition
kind: object
family: trained-model
summary: "Google DeepMind's 9-billion-parameter open-weight decoder-only language model of June 2024, trained by knowledge distillation from the 27-billion-parameter Gemma 2 model on 8 trillion tokens."
axis: architecture
source: "[[gemma2024gemma2]]"
locator: "Abstract; Sections 2, 3.1, 3.2, 4 and 5; Tables 1 and 2"
# Release
developer: "Google DeepMind"
released: "2024-06"
open-weights: yes
license: "Gemma Terms of Use"
modalities: text
config: https://huggingface.co/google/gemma-2-9b/raw/main/config.json
# Size
parameters: 9241705984
active-parameters:
layers: 42
width: 3584
ffn-width: 14336
head-dimension: 256
attention-heads: 16
key-value-heads: 8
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
training-tokens: 8000000000000
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction: no
data: "Primarily-English web documents, code and science articles; the data mixture was chosen through ablations."
# Post-training
post-training: "[[Reinforcement learning from human feedback]]"
reasoning-mode:
distilled-from: "[[Gemma 2 27B]]"
review: draft
---

**Gemma 2 9B** is the 9-billion-parameter decoder-only Transformer of the Gemma 2 family of Google DeepMind, released with open weights under the Gemma Terms of Use and trained by knowledge distillation from the family's 27-billion-parameter model, instead of next-token prediction, on 8 trillion tokens of primarily-English text. It has 42 blocks of width 3584, each with [[Grouped-query attention]]: 16 query heads and 8 key and value heads of width 256. The token mixers alternate between local [[Sliding-window attention]] over 4096 tokens and global attention over the full 8192-token context in every other layer, and the logits of every attention layer and of the final layer are soft-capped,

$$z \leftarrow \mathrm{cap}\,\tanh(z / \mathrm{cap}),$$

with $z$ the logits before they are capped, $\mathrm{cap} = 50.0$ in the attention layers and $\mathrm{cap} = 30.0$ in the final layer. Each block holds a feed-forward block with the [[GeGLU]] activation, whose two branches are of width 14336, and [[RMSNorm]] normalizes the input and output of every sub-layer, before and after it, on top of the [[Residual connection|residual connections]] between blocks; positions are encoded by [[RoPE]]. The input embedding and the output layer share their weights, over a vocabulary of 256,000 tokens inherited from Gemini, and the model is made for a context of 8192 tokens. The instruction-tuned variant is post-trained by supervised fine-tuning, then [[Reinforcement learning from human feedback|RLHF]], then averaging of the models that the pipeline produced.

> [!notation]
> - $z$ — the logits of an attention layer or of the final layer, before they are capped.
> - $\mathrm{cap}$ — the soft-cap: the bound on the logits, $50.0$ in the attention layers and $30.0$ in the final layer. The source writes `soft_cap`.

```quote
In this work, we introduce Gemma 2, a new addition to the Gemma family of lightweight, state-of-the-art open models, ranging in scale from 2 billion to 27 billion parameters. In this new version, we apply several known technical modifications to the Transformer architecture, such as interleaving local-global attentions (Beltagy et al., 2020a) and group-query attention (Ainslie et al., 2023). We also train the 2B and 9B models with knowledge distillation (Hinton et al., 2015) instead of next token prediction. [...] We train Gemma 2 27B on 13 trillion tokens of primarily-English data, the 9B model on 8 trillion tokens, and the 2B on 2 trillion tokens. [...] For post-training, we fine-tune our pre-trained models into instruction-tuned models. First, we apply supervised fine-tuning (SFT) on a mix of text-only, English-only synthetic and human-generated prompt-response pairs. We then apply RLHF on top of these models with the reward model trained on labelled English-only preference data and the policy based on the same prompts as the SFT phase. Finally, we average the models obtained after each phase to improve their overall performance.
```

## Remarks

- The architectural numbers are those of the configuration file of the released weights, which the entry links to under `config`; the repository on Hugging Face is gated behind a licence acceptance, so the file was read from the ungated copy that the repository `unsloth/gemma-2-9b` carries. Its keys give `num_hidden_layers` 42, `hidden_size` 3584, `intermediate_size` 14336, `head_dim` 256, `num_attention_heads` 16, `num_key_value_heads` 8, `vocab_size` 256000, `max_position_embeddings` 8192, `sliding_window` 4096, `rope_theta` 10000, `attn_logit_softcapping` 50.0 and `final_logit_softcapping` 30.0, and its `layer_types` alternates `sliding_attention` and `full_attention` over the 42 layers.
- The configuration and Table 1 of the report disagree on the feed-forward width: Table 1 gives 28672, which is twice the `intermediate_size` of the released weights, and the entry follows the weights, whose two branches of the gated feed-forward block are of width 14336 each. The report's parameter table agrees with that width: its 8,324,201,984 non-embedding parameters are 42 blocks of 198,195,200 parameters plus the final norm, where each block holds four attention projections, two of 3584 by 4096 and two of 3584 by 2048, two feed-forward branches of 14336 by 3584 and the projection back, and four norms.
- The report gives the parameter counts of the three models in a table: 917,962,752 embedding and 8,324,201,984 non-embedding parameters for the 9B model, 9,242,164,736 in all. The released weights hold 9,241,705,984, which the entry gives under `parameters`. The difference of 458,752 is the embedding matrix: the report's counts use the 256,128-entry vocabulary of Table 1 (917,962,752 = 256,128 × 3,584), the released weights the 256,000-entry vocabulary (917,504,000 = 256,000 × 3,584), and 458,752 = 128 × 3,584; every other parameter agrees between the two sources. The count also agrees with the tied embeddings of Table 1, since a second embedding matrix would add 917,504,000.
- The report gives the head size as 256 in Table 1 and GQA with num_groups = 2; the configuration's `head_dim` is 256, its 16 query heads and 8 key and value heads are those of Table 1, and the width of 3584 is less than 16 × 256, so the query projection of a layer is wider than the residual stream.
- The vocabulary of 256,000 is the `vocab_size` of the configuration and the size of the embedding matrix of the released weights; the report says the vocabulary is inherited from the large Gemini vocabulary of 256k entries, and gives 256,128 in Table 1.
- The 9B model is one of the two models of the family trained by knowledge distillation: the report trains the 2B and the 9B from a larger teacher, names its target distillation as the one from the 27B to the 9B, and trains them on more than 50 times the compute-optimal number of tokens, while the 27B model is released trained from scratch. The distillation objective is the cross-entropy between the teacher's and the student's next-token distributions, in place of the one-hot target; the entry records the 27B model under `distilled-from` and leaves `multi-token-prediction` at `no`, since each position predicts one next token.
- The sliding window of 4096 tokens and the global span of 8192 tokens are those of the local and the global attention layers, which alternate in every other layer, the first layer being local in the configuration of the released weights; the local layers attend to the 4096 most recent positions and the global layers to the whole context of 8192 tokens.
- The report gives no pretraining optimizer, learning-rate schedule, batch size or training precision for any of the models: Section 3 covers only the parts of pretraining that differ from Gemma 1, and the entry leaves those properties out, `precision` among them, because no source states the number formats of the training. The `torch_dtype` bfloat16 of the configuration copy that the entry read is the type of that copy, and the released weights of the official repository are stored in float32, the safetensors metadata reporting F32 for all 9,241,705,984 parameters, four bytes each; neither is a property of the training. The 9B model was trained on a 4096-chip TPUv4 configuration.
- The licence, the modalities and the release are those of the model card of `google/gemma-2-9b` and the repository of `google/gemma-2-9b`, not of the report: the card gives the weights under the Gemma Terms of Use, the inputs as text and the outputs as English text, and the repository was created on 2024-06-24. The report's first version is dated 2024-07-31, after the release. The card gives no release date, no architectural numbers and no optimizer.
- Neither the report nor the card describes a reasoning mode, so `reasoning-mode` is left empty; the report's post-training is supervised fine-tuning, RLHF and model averaging, and it states no reasoning phase.
