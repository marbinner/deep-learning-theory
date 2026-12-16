---
type: paper
title: "Optimal errors and phase transitions in high-dimensional generalized linear models"
authors: [Jean Barbier, Florent Krzakala, Nicolas Macris, Léo Miolane, Lenka Zdeborová]
year: 2019
venue: Proceedings of the National Academy of Sciences 116(12), 5451–5460
arxiv: "1708.03395"
doi: 10.1073/pnas.1802705116
summary: Proves the replica-symmetric formula for the free entropy of a random generalized linear model, and derives the Bayes-optimal estimation and generalization errors and the regions where message passing attains them.
review: draft
---

## What it shows

- Proves that the averaged free entropy of a generalized linear model with a random design converges to the extremum of the replica-symmetric potential, under the hypotheses (h1)–(h4) of the paper and either additive Gaussian noise, (h5.a), in Theorem 1 of Section 4.1, or an output that takes countably many values, (h5.b), in Theorem 1 of the supplementary information: the prior has a finite third moment and at least two points of support, the output of the observation map at one coordinate has a moment of order two plus a positive number, bounded uniformly in the input dimension, the design entries are independent with zero mean, unit variance and a finite third moment, and the output function is continuous almost everywhere.
- Derives from it the mutual information between the signal and the observations (Corollary 1), and the Bayes-optimal overlap, minimum mean-square error and generalization error, with the matrix minimum mean-square error insensitive to the sign symmetry (Theorem 2).
- Compares the information-theoretic optimum with the state evolution of generalized approximate message passing (GAMP), and so locates the region where GAMP is optimal and the region where the optimal error is not known to be attainable by an efficient algorithm (Section 2.4 and Section 3).
- Evaluates the formula for several output channels — sign-less (phase retrieval) measurements, the ReLU output, the binary and Gauss-Bernoulli perceptron and the symmetric door — and reports their phase diagrams (Section 3 and Figures 1 and 2).

## Limits

- The formula is proved for the Bayes-optimal setting: the prior and the output channel that generate the data are the ones the posterior uses. The paper says that the replica formula "relies on the Nishimori identities and does not hold out of the Bayes-optimal setting" (Section 4).
- The main theorem assumes either additive Gaussian noise of positive variance or an output that takes countably many values; the noiseless continuous case is excluded (hypothesis (h5)).
- The phase diagrams of Section 3 are numerical evaluations of the formula; the paper says it does not bound the numerical errors there.
- The paper does not prove that an efficient algorithm attains the optimal error in the hard phase; it says that this remains an open question and that the authors conjecture that none does (Section 3.1).
