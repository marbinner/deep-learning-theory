---
type: paper
title: "Classifier-Free Guidance is a Predictor-Corrector"
authors: [Arwen Bradley, Preetum Nakkiran]
year: 2025
venue: "Transactions on Machine Learning Research (2025)"
arxiv: "2408.09000"
summary: Shows by Gaussian counterexamples that CFG neither agrees between DDIM and DDPM nor samples the gamma-powered distribution, and proves that DDPM CFG is a predictor-corrector scheme.
review: draft
---

## What it shows

- Gives an analytic one-dimensional Gaussian counterexample in Section 3.1 (Counterexample 1, used for Theorem 1), whose exact CFG distributions with DDIM and DDPM differ and are both sharper than the gamma-powered distribution, and an empirically sampled one-dimensional Gaussian-mixture counterexample in Section 3.2 (Counterexample 2), where CFG with DDIM and DDPM differ and neither yields a scaled version of the gamma-powered distribution.
- States that neither guided sampler produces the gamma-powered conditional distribution for some joint distribution of data and conditioning and some guidance level (Theorem 2).
- Proves that in the SDE limit the DDPM form of CFG equals a DDIM predictor step plus a Langevin corrector step for a gamma-powered distribution with a transformed guidance scale (Theorem 3); the paper notes it analyzes the stochastic variant and leaves the deterministic variant open (Section 5.2).
- Demonstrates the predictor-corrector guidance sampler on Stable Diffusion XL and lists its design parameters (Section 5.3).

## Limits

The counterexamples are one-dimensional and often have unimodal conditional distributions, and the equivalence theorem is for the DDPM/SDE variant of CFG only; no explicit formula for the output distribution in the general multimodal conditional case is given. The paper explicitly leaves open whether tractable expressions for the CFG output distribution in terms of the unconditional and conditional data densities exist (Section 5.2). Its Gaussian counterexample with different variances compares conditional and unconditional distributions rather than two modes inside one conditioning class.
