---
type: paper
title: "Reducing Noise in GAN Training with Variance Reduced Extragradient"
authors: [Tatjana Chavdarova, Gauthier Gidel, François Fleuret, Simon Lacoste-Julien]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019)"
arxiv: "1904.08598"
summary: Shows that stochastic extragradient with independently sampled minibatches can diverge geometrically on a finite-sum bilinear game and proposes variance-reduced extragradient to reduce the noise.
review: draft
---

## What it shows

- Section 2 and Theorem 1: for any nonnegative parameter there is a finite-sum zero-sum stochastic game that is strongly monotone with parameter half that value, on which stochastic extragradient with a step size larger than the parameter diverges geometrically from every initial point other than the equilibrium; Appendix C.1 instantiates it with two terms and minibatches of size one. When the parameter is zero the game is monotone, not strongly monotone.
- Section 2.2 and Eq. (3): the divergence comes from the interaction of the rotational game dynamics with independently sampled minibatches for the extrapolation and update steps; full-batch extragradient converges on the same example.
- Section 3.3 and Figure 5: in an unconstrained finite-sum bilinear experiment, the uniformly averaged standard stochastic alternating update (AVG-AltSGD) fails to converge, while averaged variance-reduced extragradient converges.
- Section 3.2 and Theorem 2: variance-reduced extragradient (SVRE) converges linearly to a neighborhood under strong monotonicity of the finite-sum game.

## Limits

- Theorem 1 is about stochastic extragradient, not the alternating gradient descent-ascent update; the statement about AVG-AltSGD is an empirical observation on one finite-sum example and does not give a convergence or divergence rate.
- The paper does not test the same minibatch shared by both players in the alternating update, and its empirical AltSGD observation uses the standard stochastic gradient sampler rather than a controlled comparison of sampling couplings.
- The convergence guarantee for SVRE assumes strong monotonicity and a finite-sum decomposition; the paper notes that GAN noise data is not finite in practice.
