---
type: paper
title: "On Finding Local Nash Equilibria (and Only Local Nash Equilibria) in Zero-Sum Games"
authors: [Eric V. Mazumdar, Michael I. Jordan, S. Shankar Sastry]
year: 2019
venue: "ACM/IMS Journal of Data Science 2(2), 2025"
arxiv: "1901.00838"
doi: "10.1145/3728479"
summary: Proposes local symplectic surgery, whose only attracting equilibria in a zero-sum game are the differential Nash equilibria, and shows that gradient dynamics can be attracted to non-Nash critical points.
review: draft
---

## What it shows

- Simultaneous gradient descent on a zero-sum game can converge to critical points that are not local Nash equilibria: when a player's Hessian block is indefinite, the Jacobian can still have eigenvalues with strictly positive real parts, and the source's Example 4 gives such a point, which can then be a locally asymptotically stable equilibrium of the dynamics (Example 4 and the discussion after it).
- Under Assumption 1 (smoothness, Lipschitz gradient field, hyperbolic critical points) and a non-degeneracy condition on the adjustment, the adjusted flow has exactly the differential Nash equilibria as its locally asymptotically stable equilibria, and its Jacobian at critical points is symmetric, so it does not oscillate near them (Theorem 5).
- The two-timescale approximation, local symplectic surgery, tracks the adjusted flow almost surely on the event that the iterates stay bounded (Lemma 6, Theorem 7).
- On a two-dimensional game, simultaneous gradient descent converges to all four attracting equilibria, three of them local Nash, while the adjusted dynamics converges only to the local ones; on a small GAN training a mixture of eight Gaussians, simultaneous gradient descent quickly suffers mode collapse while the adjusted dynamics converges to the true distribution (Section 5).

## Limits

The analysis is local, near equilibria: limit cycles elsewhere in the space are not ruled out, and the existence of local Nash equilibria is assumed; the algorithm needs Jacobian-vector products; the noise assumptions (Assumption 3) are standard stochastic-approximation conditions and the tracking is on the event that the iterates stay bounded.
