---
type: paper
title: "Non-convex learning via Stochastic Gradient Langevin Dynamics: a nonasymptotic analysis"
authors: [Maxim Raginsky, Alexander Rakhlin, Matus Telgarsky]
year: 2017
venue: "Proceedings of the 2017 Conference on Learning Theory, PMLR 65:1674-1703"
arxiv: "1702.03849"
summary: Gives finite-time bounds on how far stochastic gradient Langevin dynamics is from the Gibbs distribution and on its excess risk for a non-convex objective, using a diffusion approximation and Wasserstein distances.
review: draft
---

## What it shows

- Stochastic gradient Langevin dynamics adds isotropic Gaussian noise of variance $2\eta/\beta$ — proportional to the step size and to the temperature $1/\beta$ — to an unbiased stochastic gradient, and it is a discretization of the overdamped Langevin diffusion whose invariant distribution is the Gibbs measure proportional to the exponential of the negative inverse temperature times the empirical risk (Section 1, Eqs. (1.3)–(1.4)).
- Under boundedness, smoothness, dissipativity and gradient-noise conditions, the distribution of the iterates is close in 2-Wasserstein distance to that of the diffusion, and the diffusion converges exponentially to the Gibbs measure, which gives a bound on the distance of the iterates to the Gibbs measure (Proposition 3.1, Proposition 3.3 and Section 3.4).
- From that bound the paper derives a non-asymptotic excess-risk bound for SGLD, with terms from the gradient noise, the generalization of the Gibbs algorithm and the suboptimality of a draw from the Gibbs measure (Theorem 2.1).

> [!notation]
> - $\beta$ — the inverse temperature parameter of the algorithm; the source writes it `\beta`.

## Limits

- The excess-risk bound needs a uniform spectral gap, and the paper's estimate of it can depend exponentially on the dimension and the inverse temperature (Section 4).
- The assumptions include a dissipative objective and a gradient-noise variance bounded by the squared norm of the gradient; the paper shows that weight decay can enforce the first and that a minibatch of size $\ell$ gives the second with a constant $1/\ell$ (Section 4).
- The result is about the Gibbs measure of the empirical risk. It does not say that the empirical Gibbs measure is close to a Bayesian posterior over functions.
