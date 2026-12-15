---
type: definition
kind: object
family: trained-model
aliases: [Baichuan-7B-Base]
summary: Baichuan's open-weight 7-billion-parameter bilingual Chinese-English language model of June 2023, pretrained on approximately 1.2 trillion tokens with rotary embeddings.
axis: architecture
source: "[[Baichuan-7B model card]]"
locator: "top of the card; Model Sources; Model Description"
# Release
developer: Baichuan Intelligent Technology
released: "2023-06"
open-weights: true
license: "Baichuan-7B License, a custom agreement that allows commercial use only with written authorization from the licensor"
modalities: text
config: https://huggingface.co/baichuan-inc/Baichuan-7B/raw/main/config.json
# Size
parameters: 7000559616
layers: 32
width: 4096
ffn-width: 11008
head-dimension: 128
attention-heads: 32
key-value-heads: 32
vocabulary: 64000
context-length: 4096
tied-embeddings: false
# Attention
token-mixer: "[[Multi-head attention]]"
positional-encoding: "[[RoPE]]"
# Feed-forward
activation: "[[SwiGLU]]"
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens: 1.2e12
data: "Various public datasets and proprietary bilingual Chinese-English corpora, optimized for Chinese; the individual datasets are not listed"
# Post-training
review: draft
---

**Baichuan-7B** is an open-weight bilingual language model of Baichuan Intelligent Technology, released with its weights on Hugging Face in June 2023: a Transformer decoder of 32 blocks of width 4096, with 7000559616 parameters, pretrained on approximately 1.2 trillion tokens of Chinese and English text and made for a context of 4096 tokens. Each block holds [[Multi-head attention]] with 32 heads of dimension 128 under [[RoPE]] rotary position embeddings, a [[SwiGLU]] feed-forward block of width 11008 — $\frac{8}{3}$ of the width — and [[RMSNorm]] applied before the attention and before the feed-forward block, each followed by a [[Residual connection]], over a 64000-token vocabulary whose input and output weights are not tied. The card says the model adopts the same design as LLaMA, and the report of its successor series says Baichuan 2 builds on it; what the card states of its own is that it is "a model with 7 billion parameters trained on approximately 1.2 trillion tokens", that "It supports both Chinese and English, with a context window length of 4096", and that it "achieves the best performance of its size on standard Chinese and English authoritative benchmarks (C-EVAL/MMLU)".

```quote
Baichuan-7B is an open-source large-scale pre-trained model developed by Baichuan Intelligent Technology. Based on the Transformer architecture, it is a model with 7 billion parameters trained on approximately 1.2 trillion tokens. It supports both Chinese and English, with a context window length of 4096. It achieves the best performance of its size on standard Chinese and English authoritative benchmarks (C-EVAL/MMLU).
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, whose address is in `config`: `num_hidden_layers` 32, `hidden_size` 4096, `intermediate_size` 11008, `num_attention_heads` 32, `vocab_size` 64000, `max_position_embeddings` 4096, `hidden_act` silu, `tie_word_embeddings` false. They agree with the table of the model card, which gives n_parameters 7000559616, n_layers 32, n_heads 32, d_model 4096, vocab size 64000 and sequence length 4096. The configuration has no key for the dimension of one attention head; it is the width 4096 divided by the 32 heads, 128, which the released implementation computes the same way. It has no key for the number of key-value heads either, so the entry fills it in from the card's n_heads of 32, with one set of queries, keys and values per head, as the released implementation does; no source states grouped-query attention.
- `parameters` is the exact count the card's table gives, 7000559616; the card's opening sentence rounds it to "7 billion parameters".
- `head-dimension` is 128 by division, as above; no source states it as a number.
- The card says the model "adopts the same model design as LLaMA" and names three parts of it: rotary-embedding as the position encoding, SwiGLU with the feed-forward width changed to $\frac{8}{3}$ of the hidden size, that is 11008, and Pre-Normalization based on RMSNorm. The entry names these in `positional-encoding`, `activation` and `normalization`, and reads the Pre-Normalization as `norm-placement: pre`; the released implementation the entry could ground the reading in applies RMSNorm to the input of the attention and of the feed-forward block of every block. The card names no residual connection and no token mixer beyond "the standard Transformer structure"; the entry names [[Residual connection]] and [[Multi-head attention]] from the implementation, which the card's design statement covers.
- The tokenizer is byte-pair encoding from SentencePiece with a vocabulary of 64000, trained on 20 million Chinese-English-majority multilingual sentences, with digits split individually and byte fallback for rare characters; the vocabulary is the `vocab_size` of the configuration and the "vocab size" of the card.
- `released: "2023-06"` is the date the weights first appeared: the Hugging Face repository record dates its creation to 13 June 2023, and no source states a release date in words. The card gives no date.
- `license`: the card names the "Baichuan-7B License" and says that, unlike LLaMA, it allows commercial purposes; the licence agreement published with the weights grants a non-exclusive, worldwide, royalty-free licence that does not include commercial use, and states that commercial use needs advance registration and written authorization from the licensor. The entry reads the two together: commercial use is allowed only with that authorization.
- `training-tokens` is the card's "approximately 1.2 trillion tokens"; no source gives an exact count.
- `optimizer`, `schedule`, `batch-size` and `precision` are left empty: the card's Training Details section refers the training settings to the code repository, and the DeepSpeed configuration there is the example for finetuning that the repository ships, not a record of the pretraining run; its example learning rate of $1\times 10^{-8}$ is no claim about pretraining. `multi-token-prediction` is left empty: no source says whether the model is trained to predict more than the next token.
- `data` is what the card discloses: "various public datasets" (Bias, Risks, and Limitations) and "proprietary bilingual Chinese-English corpora, optimized for Chinese" (Why use Baichuan-7B); the individual datasets are not listed.
- `post-training`, `reasoning-mode` and `distilled-from` are left empty: the card describes a pre-trained base model and says nothing of post-training, a reasoning mode or distillation.
- `qk-norm` is left empty: no source says whether the queries and keys are normalized before their product; the released implementation normalizes nothing before the product.
- The model has no technical report on arXiv; the report of its successor, [[yang2023baichuan]], describes Baichuan 2 as building on this model and names its rotary embeddings as consistent with Baichuan 1, and states of this model only that it was trained on 1.2 trillion tokens (line 524), nothing of its training settings. The entry cites the model card, which is the source the developer published for this model.