---
type: paper
title: "Precise characterization of the prior predictive distribution of deep ReLU networks"
authors: [Lorenzo Noci, Gregor Bachmann, Kevin Roth, Sebastian Nowozin, Thomas Hofmann]
year: 2021
venue: "Advances in Neural Information Processing Systems 34 (2021)"
arxiv: "2106.06615"
summary: Characterizes the prior predictive distribution of finite-width deep ReLU networks through Meijer-G functions, describes the joint infinite-width and infinite-depth limit, and gives the kurtosis of the output at any width and depth.
review: draft
---

## What it shows

- Characterizes the prior predictive density of the output of a finite-width fully connected ReLU network of any depth as a superposition of Meijer-G densities, one for each equivalence class of active (linear) subnetworks, with weights set by the binomial counts of active units per layer (Section 4, Theorem 4.3, proved in Appendix C.2).
- Recovers the Gaussian process limit for a single fixed input as the width grows, with a convergence proof independent of the ordering of the limits, and extends it to the joint limit where the depth grows with the width as a fixed power of the width: for an exponent below one the output tends in distribution to a Gaussian, while for an exponent of one its moments converge to those of a normal log-normal mixture, whose fit to the distribution is supported empirically (Section 5.1, Theorem 5.1).
- Computes the kurtosis of the output of a finite ReLU network at any width and depth, three times $(1 + 5/m)$ raised to the depth minus one, showing that it grows with depth and falls with width, and that at depth proportional to the width it tends to $3$ times $\mathrm{e}$ raised to five times the growth rate (Section 5.2, Eqs. (22)-(23)).
- Introduces generalized He priors, layer-variance scalings that realize a chosen predictive variance directly in function space (Section 6, Eqs. (24)-(25)).

## Limits

- The exact density results are for fully connected ReLU networks at a single fixed input, normalized in norm; the paper's Discussion says that the extension to the stochastic-process setting and to convolutional architectures is left to future work (Section 7).
- For the joint limit where the depth grows with the width as a fixed power of the width, only convergence of the moments to the normal log-normal mixture is proved; the paper notes that convergence in distribution is not established, because identifiability of the mixture by its moments is unknown, and supports the fit empirically from Figures 2 and 3.
- The results concern the prior at initialization; the paper says the role of heavy-tailedness for generalization is left open (Section 7).
