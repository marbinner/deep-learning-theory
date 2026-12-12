---
type: definition
kind: object
family: trained-model
summary: "Zhipu AI and Tsinghua University's open bilingual 6.2-billion-parameter chat model of March 2023, pretrained on about one trillion tokens of Chinese and English."
axis: architecture
source: "[[glm2024chatglm]]"
locator: "Section 1; Table 1"
# Release
developer: "Zhipu AI and Tsinghua University"
released: "2023-03-14"
open-weights: yes
license: "ChatGLM-6B License"
modalities: text
config: https://huggingface.co/THUDM/chatglm-6b/raw/main/config.json
# Size
parameters: 6.2e9
active-parameters:
layers: 28
width: 4096
ffn-width: 16384
head-dimension: 128
attention-heads: 32
key-value-heads:
vocabulary: 130344
context-length: 2048
tied-embeddings: no
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[GELU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[DeepNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 1e12
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "Chinese and English corpus"
# Post-training
post-training: "[[Reinforcement learning from human feedback]]"
reasoning-mode:
distilled-from:
review: draft
---

**ChatGLM-6B** is Zhipu AI and Tsinghua University's bilingual dialogue language model of 6.2 billion parameters, of the first generation of the ChatGLM family, released on 14 March 2023, the day the aligned ChatGLM-130B went live on chatglm.cn; the report designed it small enough to iterate fast on pre- and post-training techniques and data selection and to run on a consumer-grade graphics card under INT4 quantization ([[glm2024chatglm]], Section 1). It was pretrained on approximately one trillion tokens of Chinese and English corpus with a context length of 2,048, and the model card says the released weights are further aligned with supervised fine-tuning, feedback bootstrap and reinforcement learning from human feedback ([[glm2024chatglm]], Section 1; the model card). Its 28 blocks of width 4,096 hold [[Multi-head attention]] of 32 heads of dimension 128 and a feed-forward block of width 16,384 with the [[GELU]] activation; positions enter through a two-dimensional form of [[RoPE]], in which the two halves of each query and key rotate by separate position ids; each block normalizes its input with a [[Layer normalization (definition)]] and adds $\sqrt{2N}$ times the normalized input to the sublayer's output, $N = 28$ the number of blocks, the [[DeepNorm]] residual scale of [[GLM-130B]], with the normalization standing before the addition — and closes with a [[Residual connection]]; the tokenizer has 130,344 tokens, and the input and output embeddings are stored as separate tensors.

```quote
In addition, a smaller version, ChatGLM-6B [13], was open-sourced on the same day, attracting significantly more attention than anticipated. It was designed to have 6.2 billion parameters for 1) facilitating fast iteration of pre-and post-training techniques as well as data selection, and 2) enabling local deployment on consumer-grade graphics cards using INT4 quantization. [...] ChatGLM-6B was pre-trained on approximately one trillion tokens of Chinese and English corpus with a context length of 2,048 (2K), supplemented mostly by SFT.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, `config.json`, at the address in `config`, which gives a hidden size of 4,096, 28 layers, 32 attention heads, a feed-forward width of 16,384, a vocabulary of 130,528 and a maximum sequence length of 2,048; the released implementation, `modeling_chatglm.py`, holds a head dimension of 128 (4,096 over 32) and a default of 28 blocks for its residual scale, which the configuration agrees with. The report itself gives none of these numbers for ChatGLM-6B, and its Section 2 describes the architecture of GLM-4 rather than of this model.
- The head dimension is the hidden size divided by the number of attention heads, $4{,}096/32 = 128$. `key-value-heads` is left empty because the implementation gives every head its own key and value: the fused `query_key_value` projection maps 4,096 to $3 \times 4{,}096$, three blocks of 32 heads of 128 channels.
- The vocabulary is the 130,344 pieces of the released sentencepiece file `ice_text.model`; the configuration's `vocab_size` of 130,528 is larger than the tokenizer's, and the implementation builds both `word_embeddings` and `lm_head` from it, so the difference of 184 is presumably padding, which no source states. The entry follows the tokenizer, as the definition of the property asks.
- `tied-embeddings` is no: the implementation holds `word_embeddings` and `lm_head` as two separate tensors and does not tie their weights.
- The report says that GLM-130B, the model this one descends from, used DeepNorm and RoPE and a gated linear unit with the GeLU activation in its feed-forward blocks (Section 2), and the released implementation of ChatGLM-6B keeps DeepNorm and RoPE. Its feed-forward block, however, is a plain linear–GELU–linear block of width 16,384: the `GLU` class that `GLMBlock.mlp` instantiates applies `gelu` element-wise to the whole intermediate activation, and the file's `GEGLU` class is never instantiated, so the activation is [[GELU]] and not [[GeGLU]]. The gated linear unit the report names for GLM-130B is not what the released code of this model runs.
- The released code places the normalization before each sublayer: `input_layernorm` before the attention and `post_attention_layernorm` before the feed-forward block, so `norm-placement` is `pre`. Each residual adds $\sqrt{2N}$ times the normalized input to the sublayer's output, $N = 28$; the report gives the DeepNorm constant of a decoder-only model as $(2N)^{1/4}$ ([[DeepNorm]]), while the residual of [[GLM-130B]], whose report writes $\alpha = (2N)^{1/2}$, scales by $(2N)^{1/2}$ as this code does. A `final_layernorm` closes the network. The normalization is the layer normalization of [[Layer normalization (definition)]] with the epsilon of the configuration, $10^{-5}$.
- Positions enter through [[RoPE]] in its two-dimensional form, which the report says GLM-4 extends for the 2D positional encoding of GLM (Section 2): the configuration sets `position_encoding_2d`, and the code splits each query and key into two halves and rotates the two halves by separate position ids.
- `qk-norm` is left empty: no source states a query-key normalization, and the code's `query_key_layer_scaling_coeff` scales the attention scores layer by layer and is not a normalization.
- `parameters` carries the report's 6.2 billion, which it states for this model; `active-parameters` is left empty because the model is dense: every parameter acts on every token. The model is dense, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty, and every block uses the same multi-head attention, so `layer-pattern` is empty.
- `training-tokens` is the report's "approximately one trillion tokens". The report gives no optimizer, learning-rate schedule, batch size or training precision for this model; the released checkpoints are in float16, which says nothing of the precision of training, so `optimizer`, `schedule`, `batch-size` and `precision` are left empty. The report does not mention multi-token prediction, so `multi-token-prediction` is left empty rather than set to false. `data` is the corpus the report names, and the report gives its composition in no more detail.
- `post-training` links reinforcement learning from human feedback, which the model card names for this model; the model card also names supervised fine-tuning and feedback bootstrap, for which the catalogue has no entry, and the report says the first generation's prompt-response pairs were mostly annotated by the model developers (Section 2). `reasoning-mode` is left empty: no source states whether the model reasons. `distilled-from` is left empty: no source says the model was distilled.
- `released` is the date Table 1 of the report gives for ChatGLM-6B, 2023-03-14, which Section 1 gives as the day it was open-sourced. `open-weights` is yes because the weights are distributed from the repository. The weights are under the ChatGLM-6B License, which grants a revocable royalty-free copyright licence that bans military and illegal use and allows free commercial use after completing a questionnaire, while the repository's code is under Apache-2.0 (the model card and `MODEL_LICENSE`).