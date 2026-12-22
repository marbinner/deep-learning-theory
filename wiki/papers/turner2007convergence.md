---
type: paper
title: "Convergence of Markov processes near saddle fixed points"
authors: [Amanda G. Turner]
year: 2007
venue: "Annals of Probability 35(3):1141-1171"
doi: 10.1214/009117906000000836
summary: "Follows two-dimensional Markov processes with small fluctuations past a saddle point for times of the order of the logarithm of the system size, and finds a random limit that a Gaussian variable determines."
review: draft
---

## What it shows

- Takes a sequence of Markov processes in the plane whose fluctuations have a variance proportional to $1/N$, for a size parameter `N`. The limiting differential equation has a saddle point with the growth rate $\alpha$, and the processes start from a fixed point on the curve that leads into the saddle (Section 1).
- Theorem 5.3 describes a pure jump process in three stages. On bounded times it stays near the solution that goes into the saddle. Up to a constant before the time $\frac1{2\alpha}\log N$ it is the sum of the decaying solution and of a Gaussian variable times $N^{-1/2}\mathrm{e}^{\alpha t}$. Around that time it converges to the curve that leaves the saddle, passed at a random time.
- Theorem 6.2 is the same statement for diffusion processes.
- Section 7 derives the law of the points at which the process crosses lines through the saddle, and of its smallest distance from the saddle. The distances scale with powers of `N` that depend on the two eigenvalues.
- The examples are the OK Corral gunfight model and a model of two competing species.

## Limits

- The proof is for two dimensions and a deterministic start. The paper says that the same idea gives results for other matrices and for higher dimensions, but that this needs an analysis of the differential equation that it does not go into (Section 1, Remark 5.2).
- It gives no rate at which the errors vanish.
- The subject is probability theory. The paper does not mention learning algorithms.

> [!notation]
> - $N$ — the size parameter of the processes: the variance of their fluctuations is proportional to its inverse.
> - $\alpha$ — the positive eigenvalue of the linear part of the differential equation at the saddle. The paper writes `λ` for it.
