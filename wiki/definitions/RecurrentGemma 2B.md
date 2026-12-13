---
type: definition
kind: object
family: trained-model
summary: "Google DeepMind's open-weight 2-billion-parameter language model, the smaller of the two RecurrentGemma sizes, built on the Griffin architecture of linear recurrences and local attention."
axis: architecture
source: "[[botev2024recurrentgemma]]"
locator: "Abstract; Section 2; Table 1; Sections 3.1 and 3.2"
# Release
developer: "Google DeepMind"
released:
open-weights: yes
license: "Gemma Terms of Use"
modalities: [text]
config: https://huggingface.co/google/recurrentgemma-2b/raw/main/config.json
# Size
parameters: 2.68e9
active-parameters:
layers: 26
width: 2560
ffn-width: 7680
head-dimension: 256
attention-heads: 10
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

**RecurrentGemma 2B** is Google DeepMind's open-weight language model, the smaller of the two RecurrentGemma sizes, with 2.68 billion parameters in all and 2.03 billion of them outside the embeddings. It is built on the Griffin architecture ([[de2024griffin]]) and makes one change to it: the input embeddings are multiplied by the square root of the model width, while the factor is not applied to the output. The input and output embeddings are tied, as in Griffin. Its 26 blocks alternate two recurrent blocks that use the [[Griffin recurrence|real-gated linear recurrent unit (RG-LRU)]] with one block of [[Sliding-window attention]] over a window of 2,048 tokens, so the model carries a fixed-size state rather than a key-value cache that grows with the sequence. Each block has a width of 2,560 and an [[RMSNorm]] before each sub-block, with a [[Residual connection]] around it, and a gated feed-forward block of expansion factor 3, whose two branches are of width 7,680, with [[GeGLU]]; the attention blocks use [[RoPE]], their 10 heads are of width 256 and share one key and value head, and the vocabulary has 256,000 tokens. It was pretrained on 2 trillion tokens of the Gemma data, primarily English web documents, mathematics and code, in sequences of 8,192 tokens, and an instruction-tuned variant was then trained by instruction tuning and [[Reinforcement learning from human feedback|RLHF]].

```quote
We provide two sizes of RecurrentGemma, with 2B and 9B parameters, both trained on 2T tokens. [...] We train on sequences of 8192 tokens. We use the same pre-training data as the Gemma models, which comprises primarily English data from web documents, mathematics and code. [...] Like Gemma, we use a subset of the SentencePiece tokenizer (Kudo and Richardson, 2018), with a vocabulary size of 256k tokens.
```

## Remarks

- The architectural numbers are those of the configuration of the released weights. The official repository `google/recurrentgemma-2b` is gated behind a licence acceptance, so the configuration was read from the ungated copy that the repository `google/recurrentgemma-2b` carries on ModelScope, whose `config.json` has the same size, 875 bytes, as the file the Hugging Face repository lists; `config` gives the official address. Its keys give `num_hidden_layers` 26, `hidden_size` 2,560, `intermediate_size` 15,360, `head_dim` 256, `num_attention_heads` 10, `num_key_value_heads` 1, `vocab_size` 256,000, `attention_window_size` 2,048, `block_types` the repeating list recurrent, recurrent, attention, `hidden_activation` `gelu_pytorch_tanh`, `rope_theta` 10,000 and `rms_norm_eps` 0.000001. The report's Table 1 gives the same depth, width, RNN width, number of attention heads, vocabulary and window. Its MLP expansion factor of 3 gives two branches of width three times the model width, 7,680 each; the configuration's `intermediate_size` of 15,360 is twice that, because the Hugging Face implementation splits it between the two branches, so `ffn-width` records 7,680.
- The 26 blocks follow the pattern of two recurrent blocks to one attention block, which `layer-pattern` records. The recurrent blocks use the RG-LRU, which has no entry in the catalogue, so `token-mixer` is left empty rather than naming only the [[Sliding-window attention]] of the other blocks.
- The configuration sets `partial_rotary_factor` to 0.5, so rotary position embeddings act on half of the dimensions of each attention head. The report says that the only change to Griffin is the scaling of the input embeddings and does not mention this, so the note follows the configuration, which describes the released weights.
- The feed-forward activation is [[GeGLU]]: the Griffin paper describes a gated MLP with a GELU on one branch and an element-wise product, and the configuration names the tanh approximation of GELU. The paper writes "GeGeLU"; the catalogue entry is GeGLU.
- The report says that the input and output embeddings are tied, and `tied-embeddings` records it. The released safetensors store the tied embedding once, with no separate output-head tensor in their index, and their 10.73 GB in float32 hold exactly 2,682,862,080 parameters, which is the report's 2.68B; its 2.03B non-embedding parameters agree with that count less the 655,360,000 of the embedding.
- The report gives no optimizer, learning-rate schedule, batch size or training precision, so those properties are left empty; the `float32` of the configuration copy is the storage type of that copy and not a stated training precision. It also gives no maximum sequence length: the state is bounded and the report says that generation is not limited in length, so `context-length` is left empty.
- Every residual block has an MLP block and the architecture has no mixture of experts, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty, and `active-parameters` is left empty too. The report states no query-key normalization, reasoning mode or distillation, so `qk-norm`, `reasoning-mode` and `distilled-from` are empty.
- The report says that weight decay is not applied to the parameters of the recurrent layers and that the derivative through the square root in them is clipped to 1,000, which no property of the family records.
- The weights are released under the Gemma Terms of Use, as the model card at [huggingface.co/google/recurrentgemma-2b](https://huggingface.co/google/recurrentgemma-2b) states; the card also gives the Gemma training data and the TPUv5e hardware. Neither the report nor the card gives a release date: the report announces the release of both the pretrained and the instruction-tuned checkpoints, and its first version is dated 2024-04-11, so `released` is left empty.