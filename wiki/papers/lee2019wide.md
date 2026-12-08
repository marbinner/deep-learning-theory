---
type: paper
title: "Wide Neural Networks of Any Depth Evolve as Linear Models Under Gradient Descent"
authors: ["Jaehoon Lee", "Lechao Xiao", "Samuel S. Schoenholz", "Yasaman Bahri", "Roman Novak", "Jascha Sohl-Dickstein", "Jeffrey Pennington"]
year: 2020
venue: "Journal of Statistical Mechanics: Theory and Experiment, 2020(12), 124002"
arxiv: "1902.06720"
doi: "10.1088/1742-5468/abc62b"
summary: Shows that the training dynamics of a wide network are those of its first-order Taylor expansion at initialization, and derives closed-form Gaussian-process predictions for the squared loss.
review: draft
---

## What it shows

- The first-order Taylor expansion of a network around its initialization has linear training dynamics; for the squared loss the parameters and outputs have closed-form solutions (Section 2.2, Equations 8-11).
- Theorem 2.1: with every hidden width equal to $n$ and a learning rate below $\eta_{\mathrm{critical}} = 2(\lambda_{\min}(\Theta)+\lambda_{\max}(\Theta))^{-1}$, the trained network stays within $O(n^{-1/2})$ of the linearized network in output, in parameter displacement scaled by $\sqrt{n}$, and in kernel Frobenius norm, uniformly in time and with probability tending to one.
- Corollary 1: at infinite width the linearized output at any time $t$ is Gaussian, with an explicit mean and covariance; Theorem 2.2 extends the statement to the trained network.
- Experiments on fully connected, convolutional and wide residual networks, with squared and cross-entropy losses and with gradient descent or momentum, find the linearized dynamics close to the trained network; the agreement improves with width and worsens with dataset size (Section 3).

## Limits

- Theorems 2.1 and 2.2 are asymptotic in width; Theorem 2.1 is stated informally and assumes $\lambda_{\min}(\Theta) > 0$ and a learning rate below the critical value.
- The Gaussian distribution produced by gradient descent is not the Bayesian posterior of any probabilistic model, unlike the distribution obtained by training only the readout (Section 2.3.1).
- The agreement at finite width is an empirical observation; it is not proved for finite networks.
