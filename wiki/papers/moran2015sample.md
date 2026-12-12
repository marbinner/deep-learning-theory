---
type: paper
title: "Sample compression schemes for VC classes"
authors: [Shay Moran, Amir Yehudayoff]
year: 2016
venue: "Journal of the ACM 63(3):1-10, 2016"
arxiv: "1503.06960"
doi: "10.1145/2890490"
review: draft
summary: Restates the sample compression scheme of Littlestone and Warmuth and the bound that it implies PAC learnability, and proves that every concept class of finite VC dimension has a compression scheme of size exponential in the dimension.
---

## What it shows

- Restates the definition of a sample compression scheme of Littlestone and Warmuth: a compression map sends a labelled sample to a subsample of at most a fixed number of examples together with side information from a finite set, and a reconstruction map sends these back to a hypothesis that agrees with the sample (Section 1.2). See [[Sample compression scheme]].
- Restates the theorem that a sample compression scheme of size $k$ yields a PAC learner, with a proof sketch by a union bound over the subsamples and the side information (Theorem 1.2, Section 1.2). See [[A sample compression scheme of size k is a PAC learner]].
- Proves that every binary concept class of VC dimension $v$ has a sample compression scheme of size exponential in $v$, which is the first bound that depends on the VC dimension alone (Theorem 1.3), through a scheme whose size is a polynomial times a logarithm in terms of the VC dimension and its dual (Theorem 1.4).
- Reports that the question of Floyd and Warmuth, whether schemes of size linear in the VC dimension always exist, remains open (Section 4).

> [!notation]
> - $v$ — the VC dimension of the concept class, written `d` in the source.

## Limits

The bound of Theorem 1.2 is distribution-free and holds for every concept class that has a scheme of size $k$, but the size of the scheme the paper constructs is exponential in the VC dimension, so the generalization bound it yields is non-vacuous only at a sample size exponential in the VC dimension. The paper proves the existence of a scheme and does not give an efficient algorithm that finds a short description of an arbitrary trained model. Its main results are for binary classification with the 0--1 loss; Section 4 discusses multi-labeled classes and states the size of the scheme there in terms of the distinguishing dimension.
