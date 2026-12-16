---
type: paper
title: "Birth of a Transformer: A Memory Viewpoint"
authors: [Alberto Bietti, Vivien Cabannes, Diane Bouchacourt, Hervé Jégou, Léon Bottou]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023)"
arxiv: "2306.00802"
summary: Traces how the weight matrices of a two-layer transformer on bigram data become associative memories, with the output matrix learned before the key-query matrices that then focus attention.
review: draft
---

## What it shows

- Introduces a synthetic bigram language model in which a few trigger tokens are followed in each sequence by sequence-specific output tokens, so that some transitions must be read from the context and others can be learned from global statistics (Section 3).
- Views weight matrices as associative memories of outer products of embeddings, and shows that for near-orthogonal random embeddings gradient descent on the population loss produces a weighted sum of such outer products (Lemma 1 and Lemma 2).
- Freezes the embeddings, value and output matrices of a two-layer transformer at random initialization and trains only the second output matrix, the two key-query matrices and a linear feed-forward layer; this simplified model reproduces the induction-head behaviour of the full transformer (Section 4.2 and Section 5).
- Reports that global bigram statistics are learned first, and that the induction head develops top-down: the output matrix of the second layer can learn the correct output associations while attention is near-uniform, and only then do the key-query matrices learn to focus attention on the correct tokens (Section 5 and Figure 3).
- Gives theoretical insight into this order by showing how a few population gradient steps on the output matrix, then the second key-query matrix, then the first recover the associative memories of the induction head in a simplified population setup (Theorem 3, stated informally, and Appendix B).

## Limits

- The theoretical statements are informal and are worked out in a simplified setup with a single trigger, uniform token distributions, a loss on the second occurrence of the trigger, zero initialization and several frozen or restricted matrices (Appendix B.3); the paper says the result is informal and leaves finite dimension and finite samples to future work.
- The model freezes embeddings, value and output matrices, uses a single attention head per layer and a linear feed-forward layer; the paper discusses but does not analyze the standard transformer with learned embeddings, nonlinear MLPs and multi-head attention.
- The empirical study is on a synthetic vocabulary of 65 characters and small models; the paper says that more elaborate models — learned embeddings adapted to the data, factorized key-query and value-output matrices, non-linear feed-forward layers — are likely needed to understand transformers trained on more complex tasks such as language modeling, and that how transformers learn in richer settings is an important next step (Section 7).
- The paper's account of the global-bigram stage assumes that the feed-forward layer learns the global statistics quickly, which it motivates but does not prove for the finite models it trains.