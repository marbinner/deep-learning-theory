---
type: paper
title: "A Theoretical Analysis of Contrastive Unsupervised Representation Learning"
authors: ["Sanjeev Arora", "Hrishikesh Khandeparkar", "Mikhail Khodak", "Orestis Plevrakis", "Nikunj Saunshi"]
year: 2019
venue: "Proceedings of the 36th International Conference on Machine Learning, PMLR 97, pp. 5628-5637"
arxiv: "1902.09229"
summary: Gives the first generalization bound for contrastive representation learning, splits the unsupervised loss into a between-class part and an intraclass deviation, and shows the coefficient of the latter grows with the number of negatives.
review: draft
---

## Notation of the source

The two records of the paper give its authors in two orders: the arXiv listing, which the `arxiv` identifier of this note resolves to, gives Arora, Khandeparkar, Khodak, Plevrakis, Saunshi, and the PMLR record of the venue named below gives Saunshi, Plevrakis, Arora, Khodak, Khandeparkar. The authors are the same five in both. This note writes the order of the record its identifier resolves to, and names the venue's order here.

## What it shows

- A framework in which the inputs carry latent classes drawn from a class distribution, similar pairs come from the same class and the negative samples come from the marginal of the similar-pair distribution, so a negative is of the same class as the anchor with a known probability (Section 2).
- A bound of the supervised loss of the mean classifier of the empirical minimizer of the unsupervised loss by that loss plus a generalization term, with the class-overlap probability entering as one over one minus it (Theorem 4.1).
- A bound in which the unsupervised loss is split into the loss over pairs of different classes and an intraclass deviation of the representation, with the two entering the supervised loss with coefficients that depend on the class distribution (Theorem 4.5, Lemma 4.4).

- With $k$ negative samples the coefficient of the intraclass deviation grows with $k$ — it is of order $k$ divided by the number of classes for a uniform class distribution and $k$ much smaller than that number (Section 6.1, Theorem 6.1) — and the source argues that when $k$ is of the order of the number of classes the frequent class collisions can keep the algorithm from reaching the representation that is optimal for the supervised task (Section 6.2).
- Two examples in which increasing the number of negative samples leads the algorithm to a representation that is suboptimal for the supervised task (Appendix C, headed "Examples for Section 6.2") — one at $k$ of the order of the number of classes, in which a representation that separates every class has a higher unsupervised loss than the constant one and the algorithm picks the constant, and one at $k$ smaller than that number with clustered classes — and a controlled experiment in which using many negative samples stops helping beyond a point (Section 8.1, Figure 2).

## Limits

- The framework assumes latent classes with class-conditional distributions; the class distribution is left arbitrary ("we make no assumption about the functional form of the class-conditional distributions or of the class distribution"), and what the theorems of the main paper take to be uniform is the distribution over the classes of a downstream task: the general case is stated and proved in the appendix (Section 2, footnote 4).
- The guarantees are about the empirical minimizer of the population unsupervised loss and about a mean classifier built from the class means of the representation, not about the network trained by stochastic gradient descent; the source says its framework ignores the efficient minimization of the loss (Section 9).
- The bound of Theorem 4.5 compares the learned representation with an arbitrary one in the class and therefore says nothing about which representation the algorithm reaches; the source shows by example that the learned one can be far from the best (Section 6.2, Appendix C).
- The observation that too many negative samples hurt is an example and an experiment, not a theorem with a threshold (Sections 6.2 and 8.1).
