---
type: definition
kind: object
axis: data
summary: A text corpus reduced to binary vectors recording which words of a vocabulary occur in each chunk of consecutive records.
source: "[[prieto2026from]]"
locator: "Section 2.2"
review: draft
aliases: [BOWS data, Bag-of-Words Superposition data]
---

**Bag-of-words superposition data** is constructed from a corpus of text records. After word-level tokenization, a vocabulary of the $V$ most frequent words is kept, with common English stop-words and prepositions removed. Each record is represented by a binary bag-of-words vector in $\{0,1\}^V$ whose $j$-th entry is one if the $j$-th vocabulary word occurs in the record. For a context size $c$, each sample is the elementwise logical OR of the vectors of $c$ consecutive records, so a sample is a binary vector indicating which vocabulary words occur anywhere in that block. The dataset is the resulting collection of $n$ samples.

```quote
Let $\mathcal{C}$ be a corpus of text segmented into records (lines or paragraphs).
After word-level tokenisation, we construct a vocabulary of the $V$ most frequent words, discarding common English stop-words and prepositions. [...] Each record is then encoded as a binary bag-of-words vector $\mathbf{x}\in\{0,1\}^{V}$ whose $j$-th component is $1$ iff the $j$-th vocabulary word appears in the record. We choose a context size $c\in\mathbb{N}$.
For every contiguous block of $c$ records we take the element-wise logical or of their individual vectors, obtaining a single sample.
```

> [!notation]
> - $V$ — the number of words in the vocabulary, which is also the number of features.
> - $c$ — the context size: the number of consecutive records combined into one sample.

## Remarks

- The source writes `\mathcal{C}` for the corpus and `N` for the number of samples; this note uses the wiki's $n$ for the number of samples. It writes the corpus as a collection of records; the precise splitting is part of the source's construction.
- The main experiments of the source use WikiText-103 with $V=10{,}000$ and $c=20$, giving $n=1{,}621{,}198$ training samples and $180{,}133$ validation samples; it replicates the main results on OpenWebText (Section 2.2 and Appendix E).
- The coordinates are not independent in this data: words that occur in the same texts are active together, and their frequencies are heterogeneous. The source treats this dataset as the realistic-feature setting of [[Tied-weight autoencoder|tied-weight autoencoders]].
