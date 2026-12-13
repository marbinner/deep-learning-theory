---
type: definition
kind: object
family: trained-model
summary: "Google's multilingual T5, on Hugging Face as google/mt5-base: a 580-million-parameter encoder-decoder pre-trained on mC4, a Common Crawl corpus of 101 languages, with a 250,112-wordpiece vocabulary."
axis: architecture
source: "[[xue2021mt5]]"
locator: "Sections 3, 3.2 and 4"
# Release
developer: Google
released: "2020-10"
open-weights: yes
license: "Apache 2.0"
modalities: [text]
config: https://huggingface.co/google/mt5-base/raw/main/config.json
# Size
parameters: 580000000
active-parameters:
layers: 24
width: 768
ffn-width: 2048
head-dimension: 64
attention-heads: 12
key-value-heads:
vocabulary: 250112
context-length: 1024
tied-embeddings: no
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern: "12 encoder layers : 12 decoder layers"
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
training-tokens: 1e12
optimizer:
schedule: "[[Inverse square root schedule]]"
batch-size: "1024 sequences of length 1024"
precision:
multi-token-prediction: no
data: "The mC4 corpus of unlabeled web text in 101 languages from the public Common Crawl scrapes, under span corruption with 15% of tokens masked and a mean mask span length of 3; languages sampled with probability proportional to their number of examples to the power 0.3"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**mT5** is the multilingual variant of the T5 encoder-decoder transformer of [[xue2021mt5]], pre-trained on mC4, an extension of the C4 pipeline to natural text in 101 languages from the public Common Crawl scrapes, and trained to deviate as little as possible from the T5 recipe: the "T5.1.1" recipe it follows uses GeGLU feed-forwards and pre-trains on unlabeled data only with no dropout. Its changes to the recipe serve the multilinguality: a SentencePiece vocabulary of 250,000 wordpieces with byte fallback, which covering over 100 languages necessitates, and a language sampling that draws each language with probability proportional to its number of examples to the power 0.3, boosting low-resource languages. The entry describes the Base checkpoint, released on Hugging Face as `google/mt5-base`: a 12-layer encoder and a 12-layer decoder, each a stack of blocks of [[Multi-head attention]] with 12 heads and a [[T5 relative position bias]] on the attention logits, feed-forward blocks of [[GeGLU]] of width 2,048, [[Layer normalization (definition)|layer normalization]] placed before each sub-block, and [[Residual connection|residual connections]]; its 580 million parameters sit in a model of width 768 and a vocabulary of 250,112 tokens. All five sizes of the family — Small, Base, Large, XL and XXL — were pre-trained for 1 million steps on batches of 1024 sequences of length 1024 under an [[Inverse square root schedule|inverse square root]] learning-rate schedule with $10^4$ warm-up steps, about 1 trillion tokens in all for the variants taken together; the paper reports mT5-XXL state of the art on the classification and question-answering tasks of the xtreme benchmark.

```quote
In this paper, we introduce mT5, a multilingual variant of T5 that was pre-trained on a new Common Crawl-based dataset covering $101$ languages. [...] The model architecture and training procedure that we use for mT5 closely follows that of T5. [...] We therefore take the approach used in (Devlin, 2018; Conneau et al., 2020; Arivazhagan et al., 2019) and boost lower-resource languages by sampling examples according to the probability $p(L)\propto|L|^{\alpha}$ [...] Following XLM-R (Conneau et al., 2018), we increase the vocabulary size to $250{,}000$ wordpieces.
```

## Remarks

- The entry is the Base checkpoint, `google/mt5-base` the repository of the model card's link; the family spans five sizes, Small (about 300M parameters), Base (580M), Large (1.2B), XL (3.7B) and XXL (13B), which the paper names in Section 4; the paper reports no per-variant architecture table and no per-variant training length. The architecture numbers are read from the published `config.json` of the released weights, whose keys are `d_model` 768, `d_ff` 2048, `d_kv` 64, `num_heads` 12, `num_layers` 12, `num_decoder_layers` 12, `vocab_size` 250112, `tie_word_embeddings` false, `feed_forward_proj` `gated-gelu` and `relative_attention_num_buckets` 32; where the report and the configuration differ, the configuration describes the released weights. The `layers` property counts every block of the encoder-decoder, 12 in the encoder and 12 in the decoder, so 24 in all, as the encoder-decoder entries of this family do.
- The `parameters` value of 580,000,000 is the figure the paper names for the Base size (Section 4); the paper tabulates no more precise count and the entry reports the figure as stated. The configuration of the released checkpoint gives the architecture numbers, and where the report and the configuration differ, the configuration describes the released weights.
- The paper states the vocabulary as 250,000 wordpieces (Section 3.2); the released `config.json` sets `vocab_size` to 250,112, the size of the embedding matrix, and the entry gives that figure, as the T5 entry gives 32,128 for the size of its embedding matrix.
- The head dimension follows the convention of the T5 and ByT5 entries: the configuration gives `d_kv` 64, the inner dimension of each key and value, and `num_heads` 12, so a query head is $768/12 = 64$ wide too; `head-dimension` gives the key/value inner dimension and `key-value-heads` is left empty, the source naming no separate count of key and value heads beyond the 12 heads.
- The context length of 1,024 is the sequence length the paper reports for the pre-training (Section 4); the released configuration gives no position count. The `multi-token-prediction` property is `no` because the pre-training objective is T5's span corruption, in which the model regenerates masked spans rather than predicting more than the next token.
- The training length is 1 million steps on batches of 1024 sequences of length 1024, "corresponding to roughly 1 trillion input tokens total" for the variants taken together (Section 4); `training-tokens` gives 1e12 as the round figure the paper states, and the paper reports no per-variant breakdown. The `schedule` property is the inverse square-root schedule with $10^4$ warm-up steps that the paper says it uses, as in T5. The paper does not name a pre-training optimizer or a training precision, and the configuration gives none of them; those properties are left empty. The `post-training` property is left empty because the paper names no post-training method beyond the fine-tuning it describes in Section 4; the model card adds that the checkpoints "ha[ve] to be fine-tuned before [they are] useable on a downstream task".
- The token mixer, the normalization and the connections are those of T5, which the report says mT5 follows closely; the positional encoding is the T5 relative position bias, whose number of buckets the configuration keeps (`relative_attention_num_buckets` 32). The activation is the gated linear unit whose gate is the Gaussian error linear unit, `feed_forward_proj` `gated-gelu` in the configuration, the [[GeGLU]] entry that the T5-family entries name.
- The `released` date is the month the report first appeared on arXiv (22 October 2020, per its submission history), and the paper says its code and model checkpoints are publicly available; the licence is the Apache 2.0 the model card states.
