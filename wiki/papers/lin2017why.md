---
type: paper
title: "Why does deep and cheap learning work so well?"
authors: [Henry W. Lin, Max Tegmark, David Rolnick]
year: 2017
venue: "Journal of Statistical Physics, 168, 1223-1247"
arxiv: "1608.08225"
doi: 10.1007/s10955-017-1836-5
summary: Argues that deep learning works because physical data have simple Hamiltonians and hierarchical generative structure, formalizes renormalization as approximate information distillation, and proves no-flattening theorems.
review: draft
---

## What it shows

- A neural network with a smooth elementwise nonlinearity can approximate a multiplication gate with four neurons in one hidden layer, and a polynomial with a network whose size is independent of the tolerance (Theorem 1 and Corollary 1, Section II.3.1).
- For a Markov chain that generates the data level by level, the minimal sufficient statistics of the levels compose: there are functions that map the sufficient statistic of one level to that of the level below, so the inference problem is a composition of the steps of the generative process (Theorem 2 and Corollary 2, Section III.3).
- Renormalization can be viewed as a special case of approximate information distillation, and Lin, Tegmark and Rolnick argue that the standard renormalization procedures of statistical physics are essentially a feature extractor for a supervised target and have little to do with unsupervised pattern-finding (Section III.5).
- For a quadratic Hamiltonian and a coarse-graining that replaces each block of pixels by its average divided by the area of the block, the coefficient of the term with derivatives of order two or more is multiplied by a power of the block size that decays as the block grows, so the terms of low order are the relevant operators (Section III.5, Eq. (24)).
- Flattening a network can be exponentially costly: multiplying many variables needs a number of neurons exponential in the number of variables in a single hidden layer, while a deep binary tree of multiplication gates uses a number linear in it (Section III.8 and Appendix A), and a fast Fourier transform has a synapse-flattening cost that grows with the number of variables over its logarithm (Section III.7).

## Limits

- The paper is an argument, not a theory of trained networks: it bounds what networks can express efficiently and does not say what training finds.
- The no-flattening theorems concern expressibility and synapse or neuron counts, not learnability; the paper says so and treats learnability separately.
- The scaling of the coefficients under block averaging is attributed to a standard reference and is not derived in the paper (Section III.5).
