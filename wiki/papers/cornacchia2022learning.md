---
type: paper
title: "Learning curves for the multi-class teacher–student perceptron"
authors: [Elisabetta Cornacchia, Francesca Mignacco, Rodrigo Veiga, Cédric Gerbelot, Bruno Loureiro, Lenka Zdeborová]
year: 2023
venue: "Machine Learning: Science and Technology 4(1), 015019"
arxiv: "2203.12094"
doi: 10.1088/2632-2153/acb428
summary: Derives and proves the asymptotic generalisation error of the multi-class teacher-student perceptron, for Bayes-optimal estimation and for ridge-regularised empirical risk minimisation.
review: draft
---

## What it shows

- Defines the multi-class teacher-student perceptron: on $n$ standard Gaussian inputs in $\mathbb{R}^d$, a teacher matrix $W^\star \in \mathbb{R}^{d \times k}$ labels each input with the class of its largest teacher field, and a student perceptron is fitted to those labels (Section 1).
- Proves that the local fields of the fitted estimator are asymptotically jointly Gaussian, so that the generalisation error on a fresh input is a function of the teacher-student overlap, the student self-overlap and the teacher's self-overlap, in the limit where $n, d \to \infty$ with $n/d$ fixed (Theorem 2.1).
- Gives the generalisation error of ridge-regularised empirical risk minimisation with a convex loss as the probability that two Gaussian draws with the covariance of the overlaps fall in different classes (Corollary 2.2), and the Bayes-optimal error as a single-Gaussian probability of the same form, depending only on the overlap and obtained by extremising the free entropy (Eqs. (13) and (19)).
- Computes both for three classes, with Gaussian and with Rademacher teacher weights (Section 4). For Rademacher teachers the Bayes-optimal learning curve has a first-order transition to zero error at a sample complexity of about 2.45, while the algorithmically reachable error reaches zero at about 2.89, which the paper reads as a statistical-to-algorithmic gap (Section 4, Figure 2).
- For Gaussian teachers, reports that optimally regularised cross-entropy minimisation is close to the Bayes-optimal error, that the square loss keeps a gap from it, and that the Bayes-optimal error falls as the inverse of the sample complexity at large sample complexity while the error of empirical risk minimisation at a fixed ridge penalty falls only as its inverse square root (Section 4, Figure 4).

## Limits

- The analysis is asymptotic: $n$ and $d$ go to infinity together with $n/d$ fixed and the number of classes $k$ fixed, so nothing is proved at finite dimension or for a student with more parameters than the teacher.
- The student is a single-layer perceptron and the labels are noiseless classes; the results do not cover regression, label noise, or a hidden layer.
- The paper evaluates the Bayes-optimal free entropy numerically and reads the transition from the plotted curves; the formulas themselves are proved, the comparison with finite instances is by simulation at $d = 1000$.
- The Rademacher-teacher transition and the claim of a statistical-to-algorithmic gap are stated for three classes and supported by the AMP state evolution, which the paper notes is conjectured to be optimal among first-order methods.
