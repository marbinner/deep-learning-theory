---
type: paper
title: "Scaling Exponents Across Parameterizations and Optimizers"
authors: ["Katie Everett", "Lechao Xiao", "Mitchell Wortsman", "Alexander A. Alemi", "Roman Novak", "Peter J. Liu", "Izzeddin Gur", "Jascha Sohl-Dickstein", "Leslie Pack Kaelbling", "Jaehoon Lee", "Jeffrey Pennington"]
year: 2024
venue: "International Conference on Machine Learning 2024 (ICML), PMLR 235"
arxiv: "2407.05872"
summary: Every width-scaling parameterization can transfer hyperparameters across width once each layer gets a per-layer learning rate, and prior alignment assumptions would have excluded the best prescriptions.
review: draft
---

## What it shows

- All parameterizations — standard, neural tangent, maximal update (muP) and mean field — can perform hyperparameter transfer across width when each layer is given the per-layer learning rate exponent its alignment assumption prescribes and the per-layer constant multipliers are tuned at a base width and reused; the power-law exponent of the optimal base learning rate against model dimension is close to zero in all of them for Adam under the full-alignment exponents (-0.05, -0.02 and -0.06 for standard, NTK and muP) (Section 4.2, Figure 4).
- A novel per-layer learning rate prescription for standard parameterization — embedding learning rate of order one, hidden and readout learning rates of order $1/n$ — outperforms muP for Adam: a 15.3B-parameter standard-parameterization model outperforms the largest 26.8B-parameter muP model (Section 4.2, Table 3).
- Alignment, measured by the log alignment ratio throughout training, is intermediate and highly dynamic; the alignment assumptions of prior work are overly conservative, and the best learning rate scaling prescription would often have been excluded by them (Sections 3, 4.1, 7).
- Adam's epsilon must be scaled to avoid gradient underflow as the model grows: for mean-field parameterization, whose hidden-layer gradients scale like $1/n^{1.5}$, epsilon mitigations improve the eval loss substantially and increasingly with model size; Adam-atan2 eliminates epsilon entirely and restores scale invariance (Section 4.3).
- After mitigating epsilon underflow, theoretically equivalent parameterizations (standard + NTK, muP + mean field) perform approximately equally, showing that finite precision plays a practical role in the choice of parameterization (Section 4.3, Figure 7).
- For adaptive optimizers with parameter scaling (Adafactor family), the no-alignment exponents coincide with the global learning rate and are preferable, and all parameterizations behave similarly (Section 4.2.2).

## Limits

- The theory derives the maximum stable per-layer learning rates as a function of alignment variables in the infinite-width limit, for an MLP at batch size one and a fixed number of steps (the setup assumes the batch size is one); the experiments are on a NanoDO decoder-only Transformer on C4, batch size 256, depth 8, context length 512, 50,000 steps, no weight decay (Section 3.1, Section 4).
- The paper focuses on width scaling only; co-scaling width, depth, batch size, training horizon and weight decay together is left open (Section 6).
- The input and output dimensionality are treated as constants with respect to width, while the vocabulary size used in the experiments, 32,000, is comparable to the largest model widths (Section 6).
- The best model found is Adam + parameter scaling + NTK + no alignment, and the paper says the impact of parameter scaling on training stability and hyperparameter sensitivity needs more work (Section 4.2.2).