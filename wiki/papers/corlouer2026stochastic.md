---
type: paper
title: "Stochastic Gradient Descent in the Saddle-to-Saddle Regime of Deep Linear Networks"
authors: [Guillaume Corlouer, Avi Semler, Alexander Strang, Alexander Gietelink Oldenziel]
year: 2026
venue: arXiv preprint
arxiv: "2604.06366"
summary: Models stochastic gradient descent on deep linear networks as an anisotropic state-dependent Langevin dynamics and finds that SGD noise changes the timescale of mode learning but preserves the saddle-to-saddle order.
review: draft
---

## What it shows

- Models online mini-batch SGD on a deep linear network, in the continuous-time limit of a small constant learning rate, as an Itô stochastic differential equation with state-dependent, anisotropic Gaussian noise and derives the gradient-noise covariance matrix (Section 2.2 and Proposition 3.2, Section 3).
- Under balanced weights and aligned modes of the teacher matrix, the mode amplitudes obey independent scalar stochastic differential equations whose diffusion coefficient peaks before the corresponding mode is learned and vanishes once it is fully learned in the absence of label noise (Propositions 3.3 to 3.5, Sections 3 and 4).
- In experiments on deep linear networks with small Gaussian initialization, the modes are learned in decreasing order of singular value under gradient descent and under stochastic gradient descent; SGD slows the transitions but retains the stagewise saddle-to-saddle structure (Figure 2, whose caption reports 5 singular values of the teacher, and Appendix H, whose default task has three non-zero singular values 1.0, 0.7 and 0.4).
- The paper reports that the qualitative predictions hold when balance and alignment are relaxed in its experiments (Appendix I).

## Limits

The exact modewise decomposition assumes balanced weights and aligned modes, which the source reports are only approximately satisfied along its runs (Appendix I). The stochastic model is a continuous-time limit with a constant learning rate and online batches; the paper says it ignores finite learning-rate effects and heavy-tailed noise (Section 6). It does not analyse the noise of the initialization or a threshold on two close teacher singular values for reversing the order of learning.
