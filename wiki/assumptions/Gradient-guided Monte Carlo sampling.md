---
type: assumption
summary: The posterior is sampled with gradient-guided Monte Carlo, combined with a cyclical learning-rate schedule and the preconditioning and convergence diagnostics of Wenzel et al.
axis: algorithm
source: "[[nabarro2022data]]"
locator: "Section 4.2"
review: draft
---

In its Bayesian experiments the source samples the posterior with a gradient-guided Monte Carlo scheme, using a cyclical learning-rate schedule and the preconditioning and convergence diagnostics of [[wenzel2020how]].

```quote
This code combines a cyclical learning rate schedule (Zhang et al.,, 2019), a gradient-guided Monte Carlo (GGMC) scheme (Garriga-Alonso and Fortuin,, 2021), and the preconditioning and convergence diagnostics from Wenzel et al., (2020).
```

## Remarks

- The source reports kinetic-temperature diagnostics for the sampler in Appendix C and states that all samplers run at their desired temperature.
- Unlike [[Stochastic gradient Markov chain Monte Carlo|SG-MCMC]] the source describes this sampler by name and cites its own reference; this note records only what the source says about it.
