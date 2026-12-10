---
type: paper
title: "Statistical Learning Theory: Models, Concepts, and Results"
authors: [Ulrike von Luxburg, Bernhard Schölkopf]
year: 2011
venue: "Handbook of the History of Logic, vol. 10 (Inductive Logic), pp. 651-706"
arxiv: "0810.4752"
doi: "10.1016/B978-0-444-52936-7.50016-1"
summary: A survey of statistical learning theory that sets out the risk, empirical risk minimization, uniform convergence, the shattering coefficient, the VC dimension, and the bounds and consistency results that follow from it.
review: draft
---

## What it shows

- Sets up supervised learning as prediction from independent samples of an unknown distribution, with the risk $R(f)$ as the expected loss and the empirical risk as its average on the sample, and defines consistency of a learning algorithm as convergence in probability of its risk to the best risk in the function class ([[vonluxburg2008statistical]], Section 2).
- Defines the shattering coefficient of a function class as the largest number of labelings of $n$ points that its functions realize, and the VC dimension as the largest number of points that it shatters (Section 5).
- States the lemma of Vapnik, Chervonenkis, Sauer and Shelah, that a class of finite VC dimension has a shattering coefficient bounded by a polynomial, and uses it to bound the shattering coefficient in the uniform convergence bound of Section 5.4, which then gives the consistency of empirical risk minimization (Sections 5.3 to 5.6).
- States that uniform convergence over a function class is a necessary and sufficient condition for consistency of empirical risk minimization (Theorem 3), and that empirical risk minimization is consistent if and only if the VC dimension is finite (Theorem 6).
- Notes that the capacity concepts depend on the function class and not on the distribution, which makes the bounds distribution-free and often loose, and that the number of parameters is not the capacity: separating hyperplanes in $\mathbb{R}^d$ have VC dimension $d+1$, while thresholded sine waves on the line have infinite VC dimension with one parameter (Section 10).

## Limits

The survey is an overview and not a textbook: it states the necessity half of the uniform convergence theorem and the consistency characterization without proof, and refers to Vapnik and Chervonenkis (1971, 1981), Mendelson (2003) and Devroye et al. (1996) for the proofs. It does not treat the VC dimension of neural networks, and it says nothing about the generalization of networks trained beyond the point where the classical bounds are vacuous.
