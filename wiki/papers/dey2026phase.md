---
type: paper
title: "The Phase Transition in Online PCA Depends on $n/d\\log(d)$, not $n/d$"
authors: [Apratim Dey]
year: 2026
venue: arXiv preprint
arxiv: "2607.23914"
summary: "Proves how many samples Oja's algorithm needs from a random start to find one strong direction in high dimension, with the constant, and the random law of the overlap in the window in which it finds it."
review: draft
---

## What it shows

- Studies Oja's algorithm for online PCA with the step size $c/d$, from a random start on the sphere. The inputs are Gaussian with the covariance matrix $I+\beta v v^\top$ for a unit vector $v$, and each is used once (Section 3).
- If the step size is above a threshold, the overlap with $v$ goes to zero for every number of samples (Theorem 3.3).
- Below it, there is a critical number of samples, an explicit constant times $d\log d$. With a smaller multiple of $d\log d$ the overlap goes to zero, and with a larger one to an explicit value (Theorems 3.4 and 3.5).
- In a window of order $d$ samples around the critical number the overlap stays random in the limit. Its law is that of an explicit function of one Gaussian variable, which holds the random start and the noise of the steps (Theorem 3.6).
- The same limits hold for online SGD on the sphere, the variant of the algorithm that [[benarous2021online]] study (Theorem 5.1).
- The step size with the fewest samples is $\beta/d$. The limit of the overlap is then not the best one (Lemmas 3.7 and 3.8).

## Limits

- Theorem 3.6 is for one number of samples at a time. The authors describe the whole window as "a random path defined by the Gaussian variable" (Section 2), and their proof compares the run with one logistic curve at each step of the window (Lemma 6.6). No theorem states the convergence of the path.
- One strong direction, Gaussian inputs, and a loss that is quadratic in the weights.

> [!notation]
> - $c$ — the step size times the input dimension.
> - $\beta$ — the strength of the direction.
> - $v$ — the direction.
