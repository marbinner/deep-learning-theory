---
type: definition
kind: object
family: trained-model
summary: "Google's 20-billion-parameter encoder-decoder model of May 2022, on Hugging Face as google/ul2: pretrained on C4 with the Mixture-of-Denoisers objective and a mode tag per denoiser, reaching state of the art on 50+ NLP tasks."
axis: architecture
source: "[[tay2022ul2]]"
locator: "Sections 3.1, 3.2, 5, 5.1 and 9.1"
# Release
developer: Google
released: "2022-05"
open-weights: yes
license: "Apache 2.0"
modalities: [text]
config: https://huggingface.co/google/ul2/raw/main/config.json
# Size
parameters: 2.0e10
active-parameters:
layers: 64
width: 4096
ffn-width: 16384
head-dimension: 256
attention-heads: 16
key-value-heads:
vocabulary: 32128
context-length: 512
tied-embeddings:
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[T5 relative position bias]]"
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[Layer normalization (definition)]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 1e12
optimizer: "[[Adafactor]]"
schedule: "[[Inverse square root schedule]]"
batch-size: "1024 sequences of length 512"
precision:
multi-token-prediction:
data: "The C4 corpus of cleaned English web text, pretrained for 2 million steps on a mixture of R-, S- and X-denoising span-corruption objectives"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**UL2** is Google's 20-billion-parameter encoder-decoder language model of May 2022, the model of the framework of [[tay2022ul2]] and of its pre-training objective, the Mixture-of-Denoisers: a mixture of seven span-corruption denoisers of three kinds, R (the T5 span corruption), S (prefix language modelling, one corrupted span ending at the end of the input) and X (extreme span lengths or corruption rates), each training example marked by a paradigm token, so that the model can switch between the denoisers on demand at fine-tuning time by the mode tag [NLG], [NLU] or [S2S]. The entry describes the 20B encoder-decoder checkpoint the paper releases as open weights, on Hugging Face as `google/ul2`. Its backbone is "a pretty standard vanilla T5 Transformer" enhanced with GLU layers and T5-style relative attention: a 32-layer encoder and a 32-layer decoder, each block [[Multi-head attention]] with 16 heads of dimension 256 and a [[T5 relative position bias]] on the attention logits, feed-forward blocks of [[SwiGLU]] of width 16,384, [[Layer normalization (definition)|layer normalization]] placed before each sub-block, and [[Residual connection|residual connections]]; the width is 4,096 and the vocabulary is T5's 32k sentencepiece, 32,128 tokens in the released configuration. It was pretrained on 1 trillion tokens of the [[C4]] corpus over 2 million steps at a batch size of 1,024 sequences of length 512, with [[Adafactor]] under an [[Inverse square root schedule|inverse square root]] learning rate, and reaches state of the art on more than 50 supervised NLP tasks.

```quote
UL2 adopts a pretty standard vanilla T5 Transformer that have been enhanced with modifications that have withstood the test of time, i.e., GLU layers (Shazeer, 2020) and T5-style relative attention. To not further conflate architectural modifications with pretraining contributions, the backbone of the model remains similar to a T5-like model. [...] The model has $32$ encoder layers and $32$ decoder layers, $d_{model}$ of 4096 and $d_{ff}$ of $16384$. The dimension of each head is $256$ for a total of $16$ heads. [...] We retain the same sentencepiece tokenizer as T5 of 32k vocab size.
```

## Remarks

- The entry is the 20B encoder-decoder checkpoint, the one the paper scales up in Section 5 and releases as T5X-based weights; the paper also trains a UL2 decoder, which the entry does not describe. The architecture numbers are read from the published `config.json` of the released weights, whose keys are `d_model` 4096, `d_ff` 16384, `d_kv` 256, `num_heads` 16, `num_layers` 32, `num_decoder_layers` 32, `n_positions` 512 and `vocab_size` 32128; the paper gives the same numbers in Section 5.1. The `layers` property counts every block of the encoder-decoder, 32 in each, so 64 in all, as the encoder-decoder entries of this family do.
- The head dimension follows the convention of the T5 entry: the configuration gives `d_kv` 256, the inner dimension of each key and value, and `num_heads` 16, so a query head is $4096/16 = 256$ wide as well; `key-value-heads` is left empty, the source naming no separate count of key and value heads beyond the 16 heads.
- The `parameters` property is the paper's "approximately 20B (19.5 to be exact)" (Section 1); the paper notes that the parameter count was not tuned. The paper states the vocabulary as T5's 32k sentencepiece; the released `config.json` sets `vocab_size` to 32128, the size of the embedding matrix, and the entry gives that figure, as the T5 entry does for the same tokenizer. The configuration has no `tie_word_embeddings` key and no source states whether the input and output embeddings are tied, so `tied-embeddings` is left empty.
- The backbone is a T5 transformer: the paper says so in Section 3.2, and the released checkpoints are implemented in the T5X library with the T5 configuration family ([[roberts2022scaling]]). The positional encoding is the T5 relative position bias: the configuration keeps `relative_attention_num_buckets` 32 and `relative_attention_max_distance` 128, the two numbers of that scheme, and the paper names "T5-style relative attention". The activation is the SwiGLU of [[shazeer2020glu]]: the configuration sets `feed_forward_proj` `gated-silu` with `dense_act_fn` `silu`, and the paper cites Shazeer (2020) for its GLU layers. The normalization, its placement and the residual connections are those of T5, which the [[T5]] entry records.
- The pre-training numbers are those of Section 5.1: 1 trillion tokens of C4 over 2 million steps at a batch size of 1024, sequences of 512 tokens in and 512 out, dropout 0, on 512 TPUv4 chips; the `training-tokens` property is that 1 trillion. The `schedule` is the one Section 4.2.3 states for the Adafactor optimizer with an inverse square root learning rate, which Section 5.1 says the 20B run follows ("the same training protocol in earlier experiments"); the paper states no warmup length for the 20B run.
- The paper names no training precision; the released weights are stored as bfloat16 (`torch_dtype` in the configuration), the dtype of the release rather than a stated training precision, so `precision` is left empty, as the Flan-T5 entry records for the same reason. `multi-token-prediction` is left empty: the pre-training objective is the Mixture-of-Denoisers, next-target span corruption of one kind or another, not the multi-token-prediction objective the property names.
- The `post-training` property is left empty: the released weights are the pretrained checkpoints, and the paper's downstream use is per-task supervised fine-tuning, for which the wiki has no entry the property can take, as the T5 entry records for the same reason. The paper also applies FLAN instruction tuning to the 20B model, releasing it as Flan-UL2 (Section 5.3); that is a separate model and not the weights of this entry. `reasoning-mode` and `distilled-from` are left empty too.
- The `released` date is the month the paper first appeared and the checkpoints were announced: the arXiv v1 of 10 May 2022, with the paper's release of the 20B weights in a public bucket (Section 9.1); the Hugging Face repository `google/ul2` was created later and carries the Apache 2.0 licence its model card states. The paper releases three checkpoints, of 1.87M, 2.05M and 2.65M pre-training steps, and instructs users to prepend the mode tag [NLG] (X-denoiser), [NLU] (R-denoiser) or [S2S] (S-denoiser) to their inputs.