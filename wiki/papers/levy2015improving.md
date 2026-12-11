---
type: paper
title: "Improving Distributional Similarity with Lessons Learned from Word Embeddings"
authors: ["Omer Levy", "Yoav Goldberg", "Ido Dagan"]
year: 2015
venue: "Transactions of the Association for Computational Linguistics, volume 3, pages 211-225"
aliases: ["Levy et al. (2015)"]
url: "https://aclanthology.org/Q15-1016/"
summary: Argues that the reported advantage of neural word embeddings over count-based representations comes mostly from design choices and hyperparameter settings.
review: draft
---

## What it shows

- Four representation methods are compared under one notation: the explicit positive PMI matrix, its truncated SVD, skip-gram with negative sampling, and GloVe, all of which the source calls bag-of-words models whose representation reflects a weighted bag of co-occurring context words (Section 2).
- A set of hyperparameters is made explicit and transferred between the methods: pre-processing choices such as dynamic context windows and subsampling, association-metric choices such as the shift of the PMI matrix and context-distribution smoothing, and post-processing choices such as the eigenvalue weighting of the SVD (Section 3, Table 1).
- Under the default settings of every method, SVD of the positive PMI matrix is best on most word similarity tasks and the ranking on analogies is mixed (Section 5.1, Table 2).
- With the hyperparameters of word2vec instead, the methods change places, and with tuned hyperparameters the best configuration improves by up to 15.7 points over the default one and by over 6 points on average (Section 5.1, Tables 3 and 4).
- In a realistic setting where the hyperparameters are tuned on held-out halves of each task, the tuned configurations come within about 1% of the oracle, and no method consistently performs better than the rest (Section 5.1, Table 5).
- A larger corpus of over 10.5 billion words does not remove the effect: the source reports that the gains from more data can be smaller than the gains from tuning (Section 5.2).

## Limits

- The main comparison is on one family of tasks, word similarity and word analogy, with English Wikipedia (Section 4.2); Section 5.2 repeats part of it on a corpus of over 10.5 billion words, with a vocabulary of about 620,000 words, again keeping the words that occur at least 100 times.
- The four methods are compared with a 500-dimensional representation for the factorization methods; the source does not vary the dimension as a hyperparameter (Section 4.2).
- The finding is about the ranking of methods on these tasks, not about what any objective optimizes: the source's argument is that the design choices, not the mathematical objective, account for the reported differences (Sections 1 and 6).
