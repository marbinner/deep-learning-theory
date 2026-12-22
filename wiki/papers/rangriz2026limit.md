---
type: paper
title: "Limit Theorems for Stochastic Gradient Descent in High-Dimensional Single-Layer Networks"
authors: [Parsa Rangriz]
year: 2026
venue: "Electronic Communications in Probability 31, article 55, 1-15"
arxiv: "2511.02258"
doi: 10.1214/26-ECP804
summary: "Derives the limits of online SGD for single-index models at the critical learning rate, and shows that at information exponent two a start without overlap can attract or repel, by the activation, learning rate and noise."
review: draft
---

## What it shows

- Studies online SGD with the learning rate $c/d$ for one neuron that learns a neuron with the same activation from Gaussian inputs with noisy labels. The activation has an information exponent of at least two (Section 2, Assumption 3.1).
- Theorem 3.2: the overlap with the teacher and the squared length of the rest of the weights converge to an ordinary differential equation with an extra term from the noise of single examples. From a random start the overlap stays zero in this limit (Corollary 3.3).
- Theorem 3.5: from a random start the overlap times $\sqrt d$ converges to a linear diffusion whose coefficients depend on the length.
- At information exponent three or more this diffusion pulls the overlap back to zero (Corollary 3.6). At exactly two it can pull it back or push it away, with no universal sign (Remark 3.7).
- Works out phase retrieval: the overlap is pushed away for every admissible learning rate if the label noise is at most a threshold, and is pulled back in a narrow window of large learning rates if the noise is larger (Section 3.3).

## Limits

- The limits are for bounded times, that is, for a number of steps of order $d$. The $d\log d$ steps that a random start needs to learn are discussed and not covered (Section 4).
- One trained neuron, the same activation in the teacher, and no penalty.

> [!notation]
> - $c$ — the learning rate times the input dimension.
