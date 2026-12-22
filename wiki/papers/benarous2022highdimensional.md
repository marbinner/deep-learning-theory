---
type: paper
title: "High-dimensional limit theorems for SGD: Effective dynamics and critical scaling"
authors: [Gérard Ben Arous, Reza Gheissari, Aukosh Jagannath]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022), 25349-25362; journal version in Communications on Pure and Applied Mathematics 77(3):2030-2080 (2024)"
arxiv: "2206.04030"
doi: 10.52202/068431-1838
summary: Proves that a few summary statistics of constant-step online SGD follow a closed differential equation in high dimension, with a corrector and noise at one critical step size, for about one over the step size many steps.
review: draft
---

## What it shows

- Studies SGD with a constant step size that reads one fresh independent example at each step, and a fixed number of functions of the parameters, the summary statistics (Section 2).
- Gives two conditions under which the statistics have a limit: the step size is small enough for the statistics not to jump, and the drift and the noise of the statistics become functions of the statistics themselves (Definitions 2.1 and 2.2).
- Proves that under these conditions the path of the statistics, with time counted in units of one over the step size, converges to the solution of a stochastic differential equation (Theorem 2.3).
- Shows that the limit is gradient flow on the population loss when the step size is below a critical scale. At the critical scale there are extra terms, a corrector in the drift and possibly a diffusion (Section 2.1).
- Separates a ballistic phase, in which the statistics move by an amount of order one and follow an ordinary differential equation, from a diffusive phase, which appears after zooming in on a fixed point of that equation (Section 2.2).
- Works out matrix and tensor PCA with a fresh noisy copy of the tensor at each step: the equation in two statistics, its fixed points, and the diffusion that starts from a random initialization (Propositions 3.1, 3.3 and 3.4, Eq. (3.3)).
- Works out a two-unit ReLU network on a mixture of two Gaussians and a ReLU network on a four-cluster exclusive-or mixture, with cross-entropy and an $\ell_2$ penalty. When the noise in the data goes to zero after the dimension has gone to infinity, half of the Gaussian starts of the first reach an optimal classifier, and 3/32 of the starts of the second with four hidden units (Propositions 4.1 to 4.3, 5.1 and 5.2).
- Gives the probability of reaching an optimal classifier on the exclusive-or mixture for any fixed width. It goes to one exponentially fast in the width (Eq. (5.2)).

## Limits

- The theorem covers a number of steps of order one over the step size. The source says that this holds by construction (Section 2.2). The $O(d \log d)$ steps that a random start needs in matrix PCA are what the authors expect one could show, and not a theorem (Section 3.3).
- Every step uses a fresh example. Batches and repeated use of the data are not covered.
- The user has to find statistics that close. The paper gives a condition to check and not a way to find them.
- In the network examples the noise of the data goes to zero after the dimension goes to infinity, and the two limits are not taken together.
