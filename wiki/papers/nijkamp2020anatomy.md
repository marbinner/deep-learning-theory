---
type: paper
title: "On the Anatomy of MCMC-Based Maximum Likelihood Learning of Energy-Based Models"
authors: [Erik Nijkamp, Mitch Hill, Tian Han, Song-Chun Zhu, Ying Nian Wu]
year: 2020
venue: "Proceedings of the AAAI Conference on Artificial Intelligence (AAAI), 2020"
arxiv: "1903.12370"
summary: "Trains convolutional energy-based models by MCMC maximum likelihood, showing that non-convergent short-run sampling yields realistic samples without a valid steady state, while tuned Langevin noise learns realistic steady states."
review: draft
---

## What it shows

- Defines an energy-based model as a Gibbs–Boltzmann density proportional to `exp{-U(x;θ)}` whose partition function is intractable and never used explicitly, and takes the energy potential to be a convolutional network with one output channel (Section 2.1, Eqs. (1)–(2)).
- States that maximum-likelihood learning minimizes the Kullback–Leibler divergence between the data distribution and the model, and that its gradient is the difference between the data expectation of the derivative of the energy and the model expectation of the same derivative (Section 2.1, Eqs. (4)–(8)), approximated in practice by positive data samples and negative MCMC samples.
- Describes MCMC-based maximum-likelihood learning along two axes, the energy difference between positive and negative samples and the convergence of the sampler toward its steady state, and argues that only the first governs stability and short-run sample quality (Section 3).
- Reports that convolutional energy potentials trained by non-convergent MCMC with short-run Langevin dynamics produce realistic short-run samples, including from noise initialization, while long-run and steady-state samples are often unrealistic and much lower in energy than data, so that the learned potential is not an approximate data density (Sections 3.2 and 4.1–4.2).
- Reports that with Langevin noise included (noise indicator set to 1) and its step size tuned (about 0.015 for 32 by 32 images with pixel values in [-1, 1]), persistent initialization and 500 Langevin steps can train a convolutional potential whose long-run steady-state samples are realistic images (Sections 3.3 and 4.3).
- Reports a map of the energy landscape of a convergent model on Oxford Flowers 102, grouping metastable samples into basins (Section 4.4, Figure 9).

## Limits

- The paper is empirical: it gives no theorem that a finite-step MCMC procedure optimizes the maximum-likelihood objective over the parameters, and no mixing-rate or convergence bound for Langevin dynamics.
- The claims about realistic short-run, long-run and steady-state images are qualitative comparisons of samples, not quantitative likelihood values; the partition function is not available for these models.
- The experiments are on two-dimensional toy distributions and on images (MNIST, Oxford Flowers 102, CelebA and CIFAR-10 in Figure 7, and Oxford Flowers 102 in Figures 2 and 9); the tuning recommendations are for the models and image scales it tried, and the first-model claims are stated relative to the authors' knowledge (Sections 1.2 and 4).
- It does not establish that a tuned Langevin chain mixes between distant modes; it treats long-run chains as approximate steady-state samples even when chains cannot mix between modes (Section 2.3).
