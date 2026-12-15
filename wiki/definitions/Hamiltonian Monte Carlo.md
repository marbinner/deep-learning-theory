---
type: definition
kind: procedure
axis: algorithm
aliases: [HMC]
summary: A Markov chain Monte Carlo method that simulates Hamiltonian dynamics for an unnormalized density and accepts or rejects the endpoint, giving asymptotically exact samples from the posterior.
source: "[[izmailov2021what]]"
locator: "Section 2 and Section 4"
uses: ["[[Posterior density of the parameters]]"]
review: draft
---

**Hamiltonian Monte Carlo** (HMC) is a Markov chain Monte Carlo procedure that samples from an unnormalized posterior density by simulating the Hamiltonian dynamics of a particle whose potential energy is the negative logarithm of the density and whose momentum is drawn from a Gaussian distribution, then correcting the discretized trajectory with a Metropolis–Hastings accept-or-reject step. With a sufficiently small step size and long enough trajectories it produces asymptotically exact samples from the posterior. When each transition uses gradients over the whole training sample it is called full-batch HMC.

```quote
MCMC methods construct a Markov chain that, if simulated for long enough, generates approximate samples from the posterior.
In this work, we focus on Hamiltonian Monte Carlo (Neal et al., 2011), a method that produces
asymptotically exact samples assuming access to the unnormalized
posterior density $p(\mathcal{D}|w)p(w)$ and its gradient.
```

## Remarks

- [[izmailov2021what]] parallelize full-batch HMC over hundreds of TPUs and use up to $10^5$ leapfrog steps per iteration to reduce correlation between samples.
- [[wenzel2020how]] use HMC on a small multilayer perceptron as a reference against SG-MCMC; the main experiments of that paper use SG-MCMC because HMC is computationally infeasible there.
