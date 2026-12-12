---
type: definition
kind: object
family: trained-model
summary: "Google DeepMind's open-weight 9-billion-parameter language model, built on the Griffin architecture of linear recurrences and local attention."
axis: architecture
source: "[[botev2024recurrentgemma]]"
locator: "Abstract; Section 2; Table 1; Sections 3.1 and 3.2"
# Release
developer: "Google DeepMind"
released:
open-weights: yes
license: "Gemma Terms of Use"
modalities: [text]
config: https://huggingface.co/google/recurrentgemma-9b/raw/main/config.json
# Size
parameters: 8.58e9
active-parameters:
layers: 38
width: 4096
ffn-width: 12288
head-dimension: 256
attention-heads: 16
key-value-heads: 1
vocabulary: 256000
context-length:
tied-embeddings: yes
# Attention
token-mixer:
layer-pattern: "2 recurrent : 1 attention"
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
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 2e12
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "The Gemma pretraining data: primarily English web documents, mathematics and code, filtered to reduce unwanted or unsafe utterances and to remove personal or sensitive data and all evaluation sets, tokenized with a subset of the SentencePiece tokenizer of 256,000 tokens."
# Post-training
post-training: "[[Reinforcement learning from human feedback]]"
reasoning-mode:
distilled-from:
review: draft
---

**RecurrentGemma 9B** is Google DeepMind's open-weight language model, the larger of the two RecurrentGemma sizes, with 8.58 billion parameters in all and 7.53 billion of them outside the embeddings. It is built on the Griffin architecture ([[de2024griffin]]) and makes one change to it: the input embeddings are multiplied by the square root of the model width, while the factor is not applied to the output. The input and output embeddings are tied, as in Griffin. Its 38 blocks alternate two recurrent blocks that use the [[Griffin recurrence|real-gated linear recurrent unit (RG-LRU)]] with one block of [[Sliding-window attention]] over a window of 2,048 tokens, so the model carries a fixed-size state rather than a key-value cache that grows with the sequence. Each block has a width of 4,096 and an [[RMSNorm]] before each sub-block, with a [[Residual connection]] around it, and a gated feed-forward block of expansion factor 3, whose two branches are of width 12,288, with [[GeGLU]]; the attention blocks use [[RoPE]], their 16 heads are of width 256 and share one key and value head, and the vocabulary has 256,000 tokens. It was pretrained on 2 trillion tokens of the Gemma data, primarily English web documents, mathematics and code, in sequences of 8,192 tokens, and an instruction-tuned variant was then trained by instruction tuning and [[Reinforcement learning from human feedback|RLHF]].

```quote
We introduce RecurrentGemma, a family of open language models which uses Google’s novel Griffin architecture. Griffin combines linear recurrences with local attention to achieve excellent performance on language. It has a fixed-sized state, which reduces memory use and enables efficient inference on long sequences. We provide two sizes of models, containing 2B and 9B parameters, and provide pre-trained and instruction tuned variants for both. [...] We make only a single modification to the Griffin architecture (De et al., 2024), which is to multiply the input embeddings by a constant equal to the square root of model width.
```

## Remarks

- The architectural numbers are those of the configuration of the released weights. The official repository `google/recurrentgemma-9b` is gated, so the configuration was read from the public mirror `alpindale/recurrentgemma-9b`, a copy of it; `config` gives the official address. Its keys give `num_hidden_layers` 38, `hidden_size` 4,096, `intermediate_size` 24,576, `head_dim` 256, `num_attention_heads` 16, `num_key_value_heads` 1, `vocab_size` 256,000, `attention_window_size` 2,048, `block_types` the repeating list recurrent, recurrent, attention, `hidden_activation` `gelu_pytorch_tanh`, `rope_theta` 10,000 and `rms_norm_eps` 0.000001. The report's Table 1 gives the same depth, width, number of attention heads, vocabulary and window. Its MLP expansion factor of 3 gives two branches of width three times the model width, 12,288 each; the configuration's `intermediate_size` of 24,576 is twice that, because the Hugging Face implementation splits it between the two branches, so `ffn-width` records 12,288. The released weights agree: in the safetensors of the mirror, `gate_proj` and `up_proj` are 12,288 by 4,096 and `down_proj` is 4,096 by 12,288.
- The 38 blocks follow the pattern of two recurrent blocks to one attention block, which `layer-pattern` records. The recurrent blocks use the RG-LRU, which has no entry in the catalogue, so `token-mixer` is left empty rather than naming only the [[Sliding-window attention]] of the other blocks.
- The configuration sets `partial_rotary_factor` to 0.5, so rotary position embeddings act on half of the dimensions of each attention head. The report says that the only change to Griffin is the scaling of the input embeddings and does not mention this, so the note follows the configuration, which describes the released weights.
- The feed-forward activation is [[GeGLU]]: the Griffin paper describes a gated MLP with a GELU on one branch and an element-wise product, and the configuration names the tanh approximation of GELU. The paper writes "GeGeLU"; the catalogue entry is GeGLU.
- The report says that the input and output embeddings are tied, and `tied-embeddings` records it. The released safetensors store both, so their 19.26 GB in bfloat16 is about 9.63 billion numbers; `parameters` is the report's 8.58B, which counts the tied embedding once.
- The report gives no optimizer, learning-rate schedule, batch size or training precision, so those properties are left empty; the `bfloat16` of the configuration is the storage type of the checkpoint and not a stated training precision. It also gives no maximum sequence length: the state is bounded and the report says that generation is not limited in length, so `context-length` is left empty.
- Every residual block has an MLP block and the architecture has no mixture of experts, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty, and `active-parameters` is left empty too. The report states no query-key normalization, reasoning mode or distillation, so `qk-norm`, `reasoning-mode` and `distilled-from` are empty.
- The report says that weight decay is not applied to the parameters of the recurrent layers and that the derivative through the square root in them is clipped to 1,000, which no property of the family records.
- The weights are released under the Gemma Terms of Use, as the model card at [huggingface.co/google/recurrentgemma-9b](https://huggingface.co/google/recurrentgemma-9b) states; the card also gives the Gemma training data and the TPUv5e hardware. Neither the report nor the card gives a release date: the report announces the release of both the pretrained and the instruction-tuned checkpoints, and its first version is dated 2024-04-11, so `released` is left empty.
