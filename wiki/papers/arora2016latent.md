---
type: paper
title: "A Latent Variable Model Approach to PMI-based Word Embeddings"
authors: ["Sanjeev Arora", "Yuanzhi Li", "Yingyu Liang", "Tengyu Ma", "Andrej Risteski"]
year: 2016
venue: "Transactions of the Association for Computational Linguistics, volume 4"
arxiv: "1502.03520"
summary: Proposes a random-walk generative model of text under which pointwise mutual information is approximately an inner product of the latent word vectors.
review: draft
---

## What it shows

- A generative model of a corpus: a discourse vector performs a slow random walk on the unit sphere, a word is emitted with probability proportional to the exponential of its inner product with the discourse vector, and the word vectors are drawn from an isotropic prior with random lengths (Section 2, Equation (2.1) and the model details).
- Under that prior the partition function of the word distribution concentrates around a constant for most discourse vectors (Lemma 2.1, Equation (2.2)).
- The main theorem: the logarithm of the co-occurrence probability of two words and the logarithm of the word probability are each given, up to an error, by a squared norm of the sum of the two vectors or of the vector alone, divided by twice the dimension; jointly, the pointwise mutual information of the pair is its inner product divided by the dimension, up to an error (Theorem 2.2, Equations (2.3) to (2.5)).
- The same relation for a window of size larger than two, with an additive constant that depends on the window size (Corollary 2.3).
- A training objective derived from the theorem, a weighted squared error between the logarithm of the co-occurrence count and the squared norm of the sum of the two vectors up to a constant, and a PMI objective, together with the observation that the bias terms of GloVe and the average of context vectors in CBOW follow from the model (Section 3, including Lemma 3.1).
- An explanation of the analogy relation as a line in the embedding space (Section 4, Theorem 4.1).
- Experiments on English Wikipedia that check the concentration of the partition function, the isotropy of the singular values and a linear relation between the squared norms of the vectors and the log frequencies (Section 5.1, Figures 1 and 2).

## Limits

- The theorem is about the vectors of the generative model, not about the vectors that a training algorithm returns; the source derives objectives from it and checks its predictions empirically (Sections 3 and 5).
- The error term of the PMI relation is small but the source says that for PMI it could be comparable to the leading term, so the relation is an approximation whose accuracy is not uniform over pairs (Remarks 1 after Theorem 2.2).
- The derivation of the training objective uses a Taylor approximation and a multinomial approximation to the counts, whose error the source argues is small but does not bound (Section 3 and footnote 5).
- The model assumes an isotropic prior on the word vectors, which the source acknowledges is a simplification of the geometry of real embeddings (Section 2.2).
