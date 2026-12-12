---
type: paper
title: "Towards Understanding Knowledge Distillation"
authors: [Mary Phuong, Christoph H. Lampert]
year: 2021
venue: "Proceedings of the 36th International Conference on Machine Learning (ICML), PMLR 97:5142-5151, 2019"
arxiv: "2105.13093"
summary: Solves distillation for linear and deep linear classifiers, proves that the student recovers the teacher's weight vector once the transfer set has at least $d$ inputs, and bounds the expected transfer risk.
review: draft
---

## What it shows

- In binary classification with a fixed linear teacher, a linear student trained by gradient flow on the cross-entropy of the teacher's soft labels converges to the teacher's weight vector when the transfer set has at least $d$ examples, and to its projection onto the span of the transfer set otherwise (Theorem 1).
- For a deep linear student whose initialization satisfies the three technical conditions of its Theorem 2, the same limit holds when the transfer set has at least $d$ examples, and the student stays within a small distance of the projection otherwise (Theorem 2).
- The expected transfer risk, the probability that the student predicts a different class from the teacher, is zero when $n \ge d$ and is at most the probability that a random input makes an angle of at least one threshold with the teacher's weight vector, plus a power of a second such probability, when $n < d$ (Theorem 3).
- For a distribution with an angular margin the bound decays exponentially in $n$ (Corollary 1), and for a polynomial tail it decays as a power of a logarithm divided by the same power of $n$ (Corollary 2).
- Adding a training example never increases the angle between the student's and the teacher's weight vector (Lemma 1, "strong monotonicity").

## Limits

Everything is proved for binary classification with linear or deep linear models and a linear teacher, and the paper says that the extension to nonlinear models is future work. The risk bound is for the expected risk over the transfer set, with the student trained to convergence by gradient flow. The paper appeared at ICML 2019, Proceedings of the 36th International Conference on Machine Learning, PMLR 97:5142-5151; the arXiv version read here is the posting of 27 May 2021, post-edited to add related work.
