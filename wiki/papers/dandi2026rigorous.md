---
type: paper
title: "Rigorous Asymptotics for First-Order Algorithms Through the Dynamical Cavity Method"
authors: [Yatin Dandi, David Gamarnik, Francisco Pernice, Lenka Zdeborová]
year: 2026
venue: "COLT 2026; arXiv preprint"
arxiv: "2603.14573"
summary: Turns the dynamical cavity method of statistical physics into a proof of the dynamical mean-field equations for a fixed number of steps of a general first-order method on random data.
review: draft
---

## What it shows

- Defines a class of iterations that multiply by a random data matrix and by its transpose in turn, and apply a function of the whole past to each coordinate in between. Gradient descent on a generalized linear model, approximate message passing and power iteration are members (Definition 1.1, Section 1.1).
- Proves that for any fixed number of steps the empirical law of the coordinates of the iterates converges to the law given by the equations of [[Dynamical mean-field theory]] (Theorem 1.3).
- The entries of the data matrix are independent and sub-Gaussian. They need not be Gaussian, and the limit does not depend on their law beyond its mean and variance.
- Proves more for smooth functions with bounded derivatives: single coordinates converge, and different coordinates are independent in the limit (Theorem 2.2).
- The proof makes the cavity argument of physics precise: set one entry of the data matrix to zero, expand in this entry, and bound the rest. The equations themselves were proved before for related algorithms by other methods, such as Gaussian conditioning and a reduction to approximate message passing, as the source says (Section 1).

## Limits

- The number of steps is fixed while the size grows, and the theorem gives no rate.
- The iterate is one vector for each step, so a network with several trained units is not written out.
- The functions applied between the multiplications must be Lipschitz, which leaves out losses whose gradient grows faster than linearly.
