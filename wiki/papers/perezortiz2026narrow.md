---
type: paper
title: "Generalization performance of narrow one-hidden layer networks in the teacher-student setting"
authors: [Rodrigo Pérez Ortiz, Gibbs Nwemadji, Jean Barbier, Federica Gerace, Alessandro Ingrosso, Clarissa Lauditi, Enrico M. Malatesta]
year: 2025
venue: "arXiv preprint arXiv:2507.00629"
arxiv: "2507.00629"
doi: 10.1088/1742-5468/ae5a23
summary: "A replica analysis of a narrow one-hidden-layer student learning from a teacher of the same architecture: typical performance of Bayesian and ERM estimators, and a specialization transition as the sample-to-parameter ratio grows."
review: draft
---

## What it shows

The source writes the input dimension `N`, the number of student hidden units `K`, the number of training samples `P` and the sample-to-parameter ratio $\tilde\alpha = P/(NK)$. This wiki reserves `$K$` for a kernel, so the paper's `K` is written out as the number of student hidden units in prose and as $K_1$ in formulas.

> [!notation]
> - $N$ — the dimension of the inputs. Here $N$ is an input dimension, not a width.
> - $K_1$ — the number of hidden units of the student. Here it counts units, not a kernel.
> - $P$ — the number of training samples.
> - $\tilde{\alpha}$ — the sample-to-parameter ratio, $P/(NK_1)$: training samples per trainable parameter.

- A general replica framework for fully connected one-hidden-layer networks in the regime where the width is large yet much smaller than the input dimension, $1 \ll K_1 \ll N$, taken as the sequential limit $N \to \infty$ first and then large $K_1$ (Section 2.1, Eq. (4)): closed-form expressions for the typical generalization error of finite-temperature (Bayesian) estimators and of empirical risk minimizers, in terms of a small number of order parameters.
- The setting is teacher-student: the teacher and the student have the same parametric form, i.i.d. standard Gaussian inputs, a generic activation and a generic loss, and the labels are the teacher's outputs plus additive label noise of standard deviation controlled by a parameter the paper writes `\Delta^{\star}` (Eq. (1), Section 2.1); the numerical experiments set it to zero except in Fig. 5, which uses `\Delta^{\star}=10^{-4}`; only the first layer is trained, the student's second-layer weights being fixed at the teacher's (all-ones readout as the running example).
- A transition to a specialization phase, where the hidden units align with the teacher features, once the number of samples is large enough and proportional to the number of parameters (Section 3, Figures 1 and 2): the theory predicts the generalization error and the learning curves as functions of $\tilde\alpha$ for regression and classification, and matches runs of full-batch gradient descent and Langevin dynamics at $K_1 = 10$ and $N = 500$ except in the metastable and planted-initialisation regimes the paper reports (Section 3, Figures 2 and 3).
- A phase diagram in $\tilde\alpha$ and the $L_2$ regularization strength $\lambda$, with the optimal regularization varying discontinuously with the training set size (Section 4, Figure 5); in the Bayes-optimal setting, taking $K_1 \to \infty$ after $N \to \infty$ recovers the extensive-width Bayes-optimal error of previous work for activations without a second Hermite component (Section 4, Figure 6).

## Limits

- The computation is a replica-symmetric one; the order parameters are assumed to concentrate (permutation symmetry), not proved to.
- The teacher and the student are the same architecture, so the teacher is never narrower than the student here; the paper studies the limit where the student's width is large relative to one but small relative to the input dimension, not a student narrower than its teacher.
- The agreement with gradient descent and Langevin dynamics is numerical, at $K_1 = 10$ and $N = 500$, and the theory is controlled in the sequential limit only: joint scalings of the width with the dimension are "a consistent asymptotic extension" (Section 2.1).
- The paper was published in Journal of Statistical Mechanics: Theory and Experiment 2026(4), 043405 (2026) under DOI 10.1088/1742-5468/ae5a23, under a different title from this note's: "Generalization performance of narrow shallow neural networks in the teacher–student setting"; this note cites the arXiv version, first posted in 2025.