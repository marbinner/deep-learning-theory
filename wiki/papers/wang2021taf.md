---
type: paper
title: "Solving Systems of Random Quadratic Equations via Truncated Amplitude Flow"
authors: [Gang Wang, Georgios B. Giannakis, Yonina C. Eldar]
year: 2016
venue: "arXiv preprint, arXiv:1605.08285"
arxiv: "1605.08285"
summary: Proves that truncated amplitude flow recovers a vector from the magnitudes of its projections exactly, at a number of measurements on the order of the dimension, from an orthogonality-promoting initialization.
review: draft
---

## What it shows

- Introduces truncated amplitude flow (TAF), a two-stage algorithm for the system of quadratic equations whose labels are the squared magnitudes of the projections of one signal: an orthogonality-promoting initialization, then truncated generalized gradient iterations on the amplitude-based loss, which discards the gradient components whose estimated sign may be wrong.
- Theorem 1 (exact recovery): with a number of noiseless measurements on the order of the dimension of an arbitrary real signal under Gaussian measurement vectors, the initialization of the orthogonality-promoting method is within a relative distance of the signal with high probability, and the truncated amplitude flow iterates contract that distance geometrically, at a rate that does not depend on the dimension.
- The same contraction survives additive noise on the amplitudes, with the error bounded by a term that shrinks with the number of measurements and grows with the noise (Eq. (26), stated after Theorem 1 without a separate theorem number).
- The sample complexity ratio of the algorithm is small: the paper's numerical tests report a success rate of 100% at three measurements per unknown against the information limit of two, and over 50% at the limit itself (Section III, after Theorem 1).
- The orthogonality-promoting initialization uses a matrix built from the measurement vectors alone, truncated to the indices with the largest normalized amplitude, and so does not suffer from the heavy tails of the fourth moments that the spectral initialization of the literature has (Section II-B, Eq. (18) and the remarks after it).

## Limits

- The theory is for the noiseless, real-valued Gaussian model, with an arbitrary but fixed signal vector: the signal is not drawn from a prior, and the statement is not a statement about the dimension. The noisy case is stated as a bound whose proof the paper says is adapted from those of Theorem 1 and of another paper, not proved in full.
- The sample complexity is a number of measurements on the order of the number of unknowns, up to numerical constants; the paper says it is "theoretically order optimal" against the information limit of $2n-1$ measurements for uniqueness (Section III), but does not compute the constants.
- The truncation rule needs the true amplitudes in the index set of its Eq. (11), which are the data of the noiseless problem; the algorithm as run uses the observed amplitudes instead (Algorithm 1, step 4).
- The comparison with the Wirtinger flow variants and the success rates are numerical (Sections II and IV), at a few fixed sizes, not theorems.
- The paper is a preprint in its latest version (arXiv, updated 2017); the journal version is in an information theory journal, which this note does not cite.
