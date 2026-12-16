---
type: paper
title: "Length Generalization Bounds for Transformers"
authors: [Andy Yang, Pascal Bergsträßer, Georg Zetzsche, David Chiang, Anthony W. Lin]
year: 2026
venue: "International Conference on Machine Learning (ICML 2026)"
arxiv: "2603.02238"
summary: Defines the length complexity of a hypothesis class with respect to a representation scheme, proves that the length complexity of C-RASP has no computable bound, and that the positive fragment C-RASP+ has an exponential and optimal one.
review: draft
---

## What it shows

- Defines the length complexity of a hypothesis class with respect to a representation scheme: the minimal function that, for every bound on the description size of the hypotheses, gives a string length distinguishing any two of them (Definition 2.5). A computable bound on it would give a terminating procedure that perfectly learns any hypothesis of the class from strings up to that length (Sections 1 to 2).
- Proves that language emptiness for C-RASP is undecidable, by reduction from the solvability of Diophantine equations (Theorem 3.1), answering an open question of Chen et al. (2025).
- Concludes that the length complexity of C-RASP is not computably bounded (Corollary 3.6): there is no terminating algorithm that perfectly learns a C-RASP program of known size bound from strings of computable length, even for depth-two programs, and hence no such algorithm for transformers of depth two or beyond (Theorem 1.1, the informal version).
- Complements this with a computable bound for the positive fragment C-RASP+, equivalent to fixed-precision transformers: its length complexity is exponential in the size of the program, and the bound is optimal (Theorem 4.7).

## Limits

The results are about the learnability of the language class C-RASP and of its fragments, under the idealization that the learner must perfectly reproduce the target program's language: they say nothing about gradient descent on a particular trained network, and the non-computable bound does not say that no transformer length-generalizes on any C-RASP task. The exponential bound is for the fragment C-RASP+, not for C-RASP itself. The equivalence with transformers is the depth-preserving correspondence of Yang and Chiang (2024) and Yang et al. (2025), not a claim about trained weights.