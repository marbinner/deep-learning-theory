---
type: paper
title: "Constrained belief updates explain geometric structures in transformer representations"
authors: ["Mateusz Piotrowski", "Paul M. Riechers", "Daniel Filan", "Adam S. Shai"]
year: 2025
venue: "International Conference on Machine Learning (ICML 2025), PMLR 267:49399-49419"
arxiv: "2502.01954"
summary: "Reports that the first attention layer of a transformer trained on Mess3 data runs a constrained Bayesian belief update in the belief simplex, the best parallel approximation attention can make."
review: draft
---

## What it shows

- Reports that transformers trained on Mess3 data show two distinct fractal structures in the residual stream: one after the attention mechanism but before the MLP, and another in the final layer output, with the final representations aligning with the geometry of the theoretical belief states while the intermediate fractals take a markedly different structure (Section 4.1).
- Reports that the intermediate representation is built by an algorithm in the belief simplex carried out by the attention heads: the OV vectors cluster toward the vertices of the belief simplex, the attention weights are invariant to token identity and decay exponentially with distance, and the weighted sum of the OV vectors reproduces the observed fractal (Sections 4.2 and 4.3).
- Derives a constrained belief update equation from first principles, as the best parallel approximation a single attention layer can make to the recursive Bayesian update: the stationary belief plus independent corrections from each preceding token, and reports that it matches the observed intermediate geometry in the central range of the emission parameter (Section 4.3).
- Develops a spectral theory of the constrained updates: the learned attention weights decay exponentially at rates the spectral theory of the update predicts from the eigenvalues of the data-generating transition matrix, which explains the exponential decay of attention patterns and why multiple heads are needed for oscillatory patterns from negative eigenvalues (Section 4.4).
- Focuses on single-layer transformers to isolate the computation of the first attention layer, and reports that the principles extend to the first layer of deeper networks, where subsequent layers refine the initial constrained representations (Section 5).

## Limits

- The analysis is on the Mess3-class hidden Markov models and single-layer transformers; the extension to large language models trained on natural text is stated as an expectation, not a result (Sections 1 and 5).