---
type: result
summary: On MNIST with Gaussian input noise, a fully connected Bayesian network sampled by HMC at a low temperature matches SGD robustness while temperature one degrades faster.
rigor: empirical
provenance: published
source: "[[izmailov2021what]]"
locator: "Section 7 and Appendix F"
assumes: ["[[MNIST]]", "[[MNIST test inputs with additive Gaussian noise]]", "[[Training without data augmentation]]", "[[Centred Gaussian prior on the parameters]]", "[[Cross-entropy loss]]", "[[Hamiltonian Monte Carlo]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

On MNIST with additive Gaussian noise on the test inputs, Hamiltonian Monte Carlo at temperature $10^{-3}$ performs comparably to stochastic gradient descent and closes the robustness gap that the temperature-one posterior leaves open.

```quote
HMC can be though of as sampling points at a certain sub-optimal level of the training loss, significantly lower than that of SGD solutions.
As a result, HMC samples are individually inferior to SGD solutions.
On the original test data ensembling the HMC samples leads to strong performance significantly outperforming SGD (see section 6).
However, as we apply noise to the test data, ensembling can no longer close the gap to the SGD solutions.
To provide evidence for this explanation, we run evaluate HMC at a very low temperature $T=10^{-3}$,
as low temperature posteriors concentrate on high-performance solutions similar to the ones found by SGD.
We find that at this temperature, HMC performs comparably with SGD, closing the gap in robustness
```

## Method

The source trains a fully connected network with two hidden layers of width 256 on the original MNIST training set and evaluates on test inputs corrupted by Gaussian noise of varying scale (Appendix F). It runs Hamiltonian Monte Carlo at temperatures one and $10^{-3}$, and stochastic gradient descent, and reports test accuracy as a function of the noise scale for the posterior predictive ensembles and for individual samples (Appendix F, Figure 15).
## Remarks

- The source hypothesizes that lowering the temperature would also improve robustness on CIFAR-10-C and leaves the verification to future work.
- The main result about the in-distribution optimum at temperature one is stated separately ([[Full-batch Hamiltonian Monte Carlo at temperature one is optimal on IMDb without data augmentation]]).
