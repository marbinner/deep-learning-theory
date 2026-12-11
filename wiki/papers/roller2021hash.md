---
type: paper
title: "Hash Layers For Large Sparse Models"
authors:
  - Stephen Roller
  - Sainbayar Sukhbaatar
  - Arthur Szlam
  - Jason Weston
year: 2021
venue: "Advances in Neural Information Processing Systems 34 (NeurIPS 2021)"
arxiv: "2106.04426"
summary: "Routes each token of a Transformer to one expert feed-forward network by a hash fixed before training, with no routing parameters, no assignment algorithm and no balancing term, matching or beating learned routing."
review: draft
---

## What it shows

- In a Transformer whose feed-forward layers are replaced by mixture-of-experts layers, routing each token to one expert by a hash fixed before training (a lookup table over the vocabulary, balanced or random) matches or outperforms learned routing (Switch Transformers, BASE Layers) on language modelling over ~100B tokens (RoBERTa+cc100en) and on Reddit dialogue, using no routing parameters and no change to the objective. The sparse models are built to the computational complexity of the 11-layer dense baseline with more parameters; the paper advises comparing them with that baseline at equal computation, and notes that a larger dense model with similar total parameters can outperform them, at the cost of inference speed.
- Balanced assignment hashes and random assignment hashes perform similarly in perplexity; clustering-based hashes (k-means over token embeddings, keeping similar tokens together) perform clearly worse, while dispersing tokens within a cluster restores performance.
- Hashing on the current token beats hashing on bigrams, on the previous token, on sequence position, and on a Transformer's predicted next token; an oracle hash on the true next token essentially solves the task.
- Stacking several independent hashes over the same expert weights (MultiHash) improves perplexity over a single hash at the same parameter count.
- Against BASE Layers, which require two all-to-all communications (the first de-correlates batches to make assignment balancing more stochastic), fixed pre-computed assignments avoid the de-correlation step, worth about 11% in updates-per-second; the paper expects the difference to grow with the number of expert layers.

## Limits

The experiments scale to models of 4.5B parameters; the paper does not test the scales of the largest industrial mixture-of-experts models. The comparison is empirical: the paper proves nothing about when hash routing beats learned routing, and the analysis (Section 5.3) offers hypotheses, such as that learn-to-route matters less when the number of modules is large, rather than results.
