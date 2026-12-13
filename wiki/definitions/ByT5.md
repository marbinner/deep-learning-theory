---
type: definition
kind: object
family: trained-model
summary: "Google's token-free T5 that reads raw UTF-8 bytes, on Hugging Face as google/byt5-base: a 582-million-parameter encoder-decoder with a byte vocabulary and a three-times-deeper encoder, pre-trained on mC4 in May 2021."
axis: architecture
source: "[[xue2022byt5]]"
locator: "Sections 3.1, 3.2 and 6.2; Table 1"
# Release
developer: Google
released: "2021-05"
open-weights: yes
license: "Apache 2.0"
modalities: [text]
config: https://huggingface.co/google/byt5-base/raw/main/config.json
# Size
parameters: 582000000
active-parameters:
layers: 24
width: 1536
ffn-width: 3968
head-dimension: 64
attention-heads: 12
key-value-heads:
vocabulary: 384
context-length: 1024
tied-embeddings: no
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern: "18 encoder layers : 6 decoder layers"
positional-encoding: "[[T5 relative position bias]]"
qk-norm:
# Feed-forward
activation: "[[GeGLU]]"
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
training-tokens:
optimizer:
schedule:
batch-size: "2^20 tokens per batch"
precision:
multi-token-prediction: no
data: "The mC4 corpus of unlabeled multilingual web text, under span corruption with a mean mask span length of 20 bytes; the paper reports no token count"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**ByT5** is the token-free variant of the T5 encoder-decoder transformer of [[xue2022byt5]]: it feeds the UTF-8 bytes of the text directly into the model, without a tokenizer or any text preprocessing, embedding them with a vocabulary of the 256 byte values and 3 reserved IDs for padding, end-of-sentence and an unused unknown token, so that its vocabulary-related matrices hold 0.1% of its parameters, against the 66% that the vocabulary and softmax output matrices hold in mT5-Base. It follows mT5 with three changes, as its Section 3.1 names them: it dispenses with the SentencePiece vocabulary and feeds UTF-8 bytes directly into the model without any text preprocessing; the span-corruption pre-training objective masks byte spans of mean length 20 rather than 3 subword tokens, reusing the final 100 byte IDs as sentinel tokens; and the encoder is three times the depth of the decoder, a balance the paper's ablations find better than balanced or heavy-decoder stacks, which the paper suspects matters most in vocabulary-free models. Its hidden and feed-forward widths are chosen parameter-matched with [[mT5]] at a feed-forward-to-model width ratio of about 2.5, as Kaplan et al. recommend. The entry describes the Base size, released on Hugging Face as `google/byt5-base`: an 18-layer encoder and a 6-layer decoder, each a stack of blocks of [[Multi-head attention]] with 12 heads and a [[T5 relative position bias]] on the attention logits, feed-forward blocks of [[GeGLU]] of width 3,968, [[Layer normalization (definition)|layer normalization]] placed before each sub-block, and [[Residual connection|residual connections]]; its 582 million parameters sit in a model of width 1,536 and a byte vocabulary of 384. It was pre-trained for 1 million steps on batches of $2^{20}$ tokens of the mC4 corpus, at a sequence length of 1,024 bytes, and the paper reports it competitive with parameter-matched mT5 and markedly more robust to noise.

```quote
Our goal in designing ByT5 is to take an existing token-based model and perform the minimal set of modifications to make it token-free, thereby limiting experimental confounds. [...] First and foremost, we dispense with the SentencePiece Kudo and Richardson (2018) vocabulary and feed UTF-8 bytes directly into the model without any text preprocessing. [...] Third, we find that ByT5 performs best when we decouple the depth of the encoder and decoder stacks. [...] Specifically, we set our encoder depth to $3$ times that of the decoder. [...] Like mT5, we set our sequence length to $1024$ (bytes rather than tokens), and train for $1$ million steps over batches of $2^{20}$ tokens.
```

## Remarks

- The entry is the Base checkpoint, the repository `google/byt5-base` the plan's line names. The architecture numbers are read from the published `config.json` of the released weights, whose keys are `d_model` 1536, `d_ff` 3968, `d_kv` 64, `num_heads` 12, `num_layers` 18, `num_decoder_layers` 6, `vocab_size` 384, `tie_word_embeddings` false, `feed_forward_proj` `gated-gelu` and `relative_attention_num_buckets` 32; where the report and the configuration differ, the configuration describes the released weights. The `layers` property counts every block of the encoder-decoder, 18 in the encoder and 6 in the decoder, so 24 in all, as the encoder-decoder entries of this family do.
- The report gives the Base size a `d_model` of 1,536, a `d_ff` of 3,968 and 18/6 encoder/decoder layers (Table 1), which the configuration agrees with. The paper names the parameter count only as 582M in the same table and writes it as 582000000; the released checkpoint carries no stated parameter count.
- The head dimension follows the convention of the T5 and Flan-T5 entries: the configuration gives `d_kv` 64, the inner dimension of each key and value, and `num_heads` 12, so a query head is $1536/12 = 128$ wide while a key and value head is 64 wide; `head-dimension` gives the key/value inner dimension and `key-value-heads` is left empty, the source naming no separate count of key and value heads beyond the 12 heads.
- The vocabulary of 384 is the `vocab_size` of the configuration, the size of the embedding matrix; the report names the 256 byte values and the 3 reserved IDs (padding, end-of-sentence and an unused unknown token) but states no total, and the 100 sentinel IDs it reuses are byte IDs, not additional entries. The report does not state the number as one figure.
- The context length of 1,024 is the sequence length the paper reports (Section 3.1, in bytes rather than tokens); the configuration does not give one. The `multi-token-prediction` property is `no` because the pre-training objective is span corruption, in which the model regenerates masked spans rather than predicting more than the next token.
- The paper does not name a pre-training optimizer, a learning-rate schedule or a training precision, and the configuration gives none of them; those properties are left empty. The paper reports the training length (1 million steps), the batch ($2^{20}$ tokens) and the sequence length (1,024 bytes) but no total token count, so `training-tokens` is left empty. The `data` property names the pre-training corpus the report and the model card state: mC4, the multilingual corpus, without the supervised multi-task mixture of T5. The wiki has no entry for mC4, and none for an optimizer or a schedule the report could name, so those are left empty.
- The token mixer, the normalization and the connections are those of T5 and mT5, which the report says ByT5 follows "in all settings" apart from its three changes; the positional encoding is the T5 relative position bias, whose two numbers the configuration keeps (`relative_attention_num_buckets` 32). The activation is the gated linear unit whose gate is the Gaussian error linear unit, `feed_forward_proj` `gated-gelu` in the configuration, the [[GeGLU]] entry that the T5-family entries name.
- The `released` date is the month the report first appeared on arXiv (28 May 2021), when the paper says it released the models with its code; the Hugging Face repository `google/byt5-base` was created on 2 March 2022. The licence is the Apache 2.0 the model card states.
