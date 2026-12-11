---
type: paper
title: "GloVe: Global Vectors for Word Representation"
authors: ["Jeffrey Pennington", "Richard Socher", "Christopher D. Manning"]
year: 2014
venue: "Proceedings of the 2014 Conference on Empirical Methods in Natural Language Processing (EMNLP), pages 1532-1543, Doha, Qatar"
aliases: ["Pennington et al. (2014)"]
url: "https://aclanthology.org/D14-1162/"
summary: Fits the logarithm of the word-word co-occurrence matrix by a weighted least squares over a product of two vectors and two biases.
review: draft
---

## What it shows

- A derivation from ratios of co-occurrence probabilities to a log-bilinear model: the inner product of the two word vectors plus a bias for each word equals the logarithm of the number of times one word occurs in the context of the other (Section 3, Equations (1) to (7)).
- A weighted least-squares objective for that model, a sum over all word pairs of a weight times the squared difference between the model and the logarithm of the co-occurrence count, with a weighting function that vanishes at zero, does not over-weight rare pairs and does not over-weight frequent ones, and the choice of a power of the ratio of the count to a maximum count with exponent three quarters (Section 3, Equations (8) and (9)).
- The model is trained by stochastic gradient descent, with AdaGrad, on the nonzero entries of the co-occurrence matrix only, which the source motivates by the complexity of the model depending on the number of nonzero elements of the matrix (Sections 3.2 and 4.2).
- On the word analogy task the model reaches 75.0% accuracy, and it is compared with the skip-gram model of Mikolov et al. and with SVD-based count models on word similarity and named-entity recognition (Sections 4.2 to 4.4, Table 2).
- A comparison of the model's vectors with those of the skip-gram model, in which the source reports that GloVe consistently outperforms word2vec for the same corpus, vocabulary, window size and training time (Section 4.7).

## Limits

- The log-bilinear form is derived from desiderata on the ratio of co-occurrence probabilities, not proved: the source selects the form of the function by requiring it to depend on the difference of the word vectors and to be a homomorphism from addition to multiplication (Section 3).
- The weighting function and its exponent are chosen by experiment; the source says that the performance depends weakly on the cutoff, which it fixes at 100, that the exponent of three quarters gives a modest improvement over a linear version with exponent one, and that it uses three quarters in all its experiments (Sections 3 and 4.2).
- The corpus, vocabulary and training details of the experiments are those of the source's own setup (Section 4.1); the results are not an analysis of what the objective's optimum is.
