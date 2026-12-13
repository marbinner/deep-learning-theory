---
type: paper
title: "Reformer: The Efficient Transformer"
authors: [Nikita Kitaev, "Łukasz Kaiser", Anselm Levskaya]
year: 2020
venue: "International Conference on Learning Representations (ICLR) 2020"
arxiv: "2001.04451"
summary: Introduces the Reformer, a transformer with locality-sensitive hashing attention and reversible residual layers, whose attention cost grows as L log L in the sequence length instead of L squared.
review: draft
---

## What it shows

- Replaces dot-product attention with one that computes, for each query, only the scores against the keys that fall in the same bucket of a locality-sensitive hash, restricting the set a query attends to and cutting the cost of attention from $O(L^2)$ to $O(L \log L)$ in the sequence length (Section 2, "Hashing attention" and "LSH attention"; the abstract).
- Uses an angular locality-sensitive hashing scheme: with a fixed random matrix of size $[d_k, b/2]$, the hash of a vector is the argmax of the concatenation of its projection and its negation, so nearby vectors get the same hash with high probability and hash buckets are of similar size with high probability (Section 2, "Locality sensitive hashing").
- Shares the query and key projections and normalizes the keys to unit length, so that a key hashes like its query; a model that does so is a shared-QK transformer (Section 2, "Where do Q, K, V come from?" and "Hashing attention").
- Sorts the queries and keys by hash bucket, then by sequence position within a bucket, and computes attention in chunks of consecutive sorted queries attending to each other and one chunk back, with the chunk length set to twice the sequence length over the number of buckets in practice (Section 2, "LSH attention").
- Reduces the probability that similar items fall in different buckets by running several rounds of hashing in parallel, taking the union of the sets each round allows (Section 2, "Multi-round LSH attention"; Appendix A), and forbids a token from attending to itself, except when it has no other valid target, because a query's dot product with itself dominates in a shared-QK formulation (Section 2, "Causal masking for shared-QK attention").
- Reports on a synthetic symbol-duplication task that a one-layer transformer trained from scratch with four hash rounds reaches almost perfect accuracy, and that its accuracy becomes perfect when evaluated with eight hashes, while a model trained with full attention can be used with LSH attention at some loss of accuracy (Section 2.1, Table 2), and on ImageNet-64 generation that LSH attention becomes more accurate as the number of hashes grows, almost matching full attention at eight rounds (Section 5, "LSH attention in Transformer").
- Replaces the standard residual connections with reversible ones, so that the activations of every layer are recovered from those of the following layer and the training memory no longer grows with the number of layers (Section 3, "RevNets" and "Reversible Transformer"), and reports that the reversible transformer performs the same as the standard one at the same parameter count (Section 5, "Effect of reversible layers").
- Reports that the Reformer matches full-attention transformer results on enwik8 with 64K-token sequences and on ImageNet-64 generation with 12K-token sequences while being much faster and more memory-efficient (Section 1), and trains up to 20-layer models on a single core (Section 5, "Large Reformer models").

## Limits

The paper is a systems and experiments paper: the LSH attention has no guarantee that the approximate attention is close to the exact one on a trained model, and its accuracy is reported as an experiment on two tasks. The hashing scheme is stated as requiring only that nearby vectors collide with high probability and that buckets be of similar size, not as a bound on the attention error (Section 2, "Locality sensitive hashing"). LSH attention is an approximation for full attention (Section 5), and the paper says the number of hashes can be raised at evaluation time to produce more accurate results (Section 5). The reversible layers change the model but the paper reports their effect on training as negligible in the configurations it tried (Section 1).
