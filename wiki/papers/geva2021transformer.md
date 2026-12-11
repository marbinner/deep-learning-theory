---
type: paper
title: "Transformer Feed-Forward Layers Are Key-Value Memories"
authors: [Mor Geva, Roei Schuster, Jonathan Berant, Omer Levy]
year: 2021
venue: "Proceedings of the 2021 Conference on Empirical Methods in Natural Language Processing (EMNLP 2021)"
arxiv: "2012.14913"
summary: Shows that transformer feed-forward layers act as key-value memories, with keys correlated with human-interpretable input patterns and values inducing distributions over the next token, mostly in the upper layers.
review: draft
---

## What it shows

- Observes that a position-wise feed-forward layer is almost the same as a key-value neural memory, the only difference being that the memory normalizes the key coefficients with a softmax and the transformer does not.
- On a 16-layer transformer language model trained on WikiText-103, retrieves the training prefixes that most strongly activate each key and has experts annotate them: every sampled key has at least one human-recognizable pattern, with 3.6 patterns per key on average, and 65% to 80% of retrieved prefixes fall under one of them.
- Finds that lower layers are dominated by shallow patterns, often sharing the last word, while upper layers are dominated by semantic patterns.
- Finds that value vectors, projected onto the output vocabulary, agree with the next token of the key's top trigger example increasingly from layer 11 onward, reaching 3.5% agreement against 0.0004% for a random token.
- Finds that a layer's output is usually a composition of many memories, different from the prediction of every single memory in at least about 68% of examples, and that residual connections refine the prediction from layer to layer.

## Limits

The analysis is of one 16-layer language model trained on WikiText-103, and the pattern labels come from human annotation of the top 25 retrieved prefixes for 160 sampled keys. The paper says the observation that feed-forward layers are key-value memories generalizes to other transformers, but leaves verification to future work. It studies the feed-forward layer in isolation and does not claim that every fact is stored in one key-value pair.
