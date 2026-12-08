---
type: paper
title: "Gaussian process behaviour in wide deep neural networks"
authors: [Alexander G. de G. Matthews, Mark Rowland, Jiri Hron, Richard E. Turner, Zoubin Ghahramani]
year: 2018
venue: "arXiv preprint"
arxiv: "1804.11271"
summary: Proves that wide fully connected networks with Gaussian weights converge in distribution to a Gaussian process when the widths of all hidden layers grow together, and compares finite Bayesian networks with their Gaussian process limits.
review: draft
---

## What it shows

- Proves, in Theorem 4, that a random fully connected network with a continuous nonlinearity obeying the linear envelope property of Definition 1 converges in distribution to a Gaussian process as strictly increasing width functions go to infinity, with mean zero and the covariance of the recursion of Lemma 2.
- States the equally wide case as Corollary 5, where every hidden layer has the same width $m$ and $m \to \infty$.
- Gives the proof in Section 6 and Appendices A and B, by reducing to finite linear projections (Lemma 6) and applying a central limit theorem for exchangeable sequences (Lemma 10).
- Measures the distance between finite random networks and their Gaussian process limits with maximum mean discrepancy, for three width functions, and reports that it falls as the width grows and that convergence is slower as depth grows, in Section 4 and Figure 2.
- Compares exact Gaussian process inference with Hamiltonian Monte Carlo inference in finite Bayesian networks of three hidden layers and 50 units, and reports close agreement on five of six datasets; the yacht dataset, the one with the highest input dimension, is the exception, in Section 5 and Table 1.
- Discusses in Section 7 why Gaussian process behaviour may not be wanted, because a Gaussian process with a fixed kernel does not learn a hierarchical representation, and reviews alternatives that avoid it.

## Limits

- Convergence is in distribution over a countable set of inputs, with respect to the product topology. The paper says in Section 2.2 that continuity, boundedness and differentiability of sample paths are not covered.
- The theorem is about the prior at initialization; it makes no claim about networks trained by gradient descent.
- The empirical comparison is limited to small networks and low-dimensional datasets because the Markov chain Monte Carlo inference is expensive, as the paper says in Section 5.3.
- This arXiv version substantially extends a paper published at ICLR 2018, as its arXiv comment says; the record does not name a journal where this version appeared.