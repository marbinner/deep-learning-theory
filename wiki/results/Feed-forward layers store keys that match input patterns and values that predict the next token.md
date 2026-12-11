---
type: result
summary: In a 16-layer language model trained on WikiText-103, every sampled feed-forward key matches a human-recognizable input pattern, and values in the upper layers predict the token that follows the key's pattern far better than chance.
rigor: empirical
provenance: published
source: "[[geva2021transformer]]"
locator: "Sections 3, 4 and 5.1"
assumes: ["[[WikiText-103]]"]
unreported: [initialization, objective, algorithm, regime]
architectures: ["[[Transformers]]"]
shows: ["[[Key-value memory in feed-forward layers]]"]
review: draft
---

In a 16-layer transformer language model trained on WikiText-103, with hidden dimension 1,024 and 4,096 units per feed-forward layer, each feed-forward layer is read as a [[transformer feed-forward layer as a key-value memory]]. For 160 sampled keys, ten per layer, every key has at least one human-recognizable pattern in the training prefixes that most strongly activate it, with 3.6 patterns per key on average, and 65% to 80% of the retrieved prefixes fall under one of the identified patterns.

Lower layers (1 to 9) are dominated by shallow patterns, often sharing the last word, while upper layers (10 to 16) are dominated by semantic patterns. Values projected onto the output vocabulary agree with the next token of the key's top trigger example increasingly from layer 11, reaching 3.5% agreement against 0.0004% for a random token. A layer's output differs from the prediction of every one of its memories in at least about 68% of examples, so the layer's output is usually a composition of many memories rather than one.

```quote
We show that feed-forward layers in transformer-based language models operate as key-value memories, where each key correlates with textual patterns in the training examples, and each value induces a distribution over the output vocabulary.
```

## Method

The model is the 16-layer transformer language model of Baevski and Auli trained on WikiText-103, with hidden dimension 1,024 and 4,096 units per feed-forward layer, giving 65,536 keys. The authors sample ten keys per layer and retrieve the top 25 training prefixes that most strongly activate each key, computed as the ReLU of the inner product of the prefix representation with the key. NLP graduate students label the patterns, classifying each as shallow or semantic, and a pattern is kept if at least three prefixes contain it. To test the values, the authors project each value onto the output vocabulary with the output embedding matrix and a softmax, and compare its top prediction with the next token of the key's top trigger example. The layer-level composition is measured on 4,000 random validation prefixes.

## Remarks

The analysis is of one model and one corpus. The paper says that its formulation of feed-forward layers as key-value memories generalizes to any transformer, but leaves verification to future work. It studies the feed-forward layer in isolation and does not claim that every fact is stored in a single key-value pair; the composition result points the other way.
