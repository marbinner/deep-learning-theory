---
type: paper
title: "An Empirical Model of Large-Batch Training"
authors:
  - Sam McCandlish
  - Jared Kaplan
  - Dario Amodei
  - OpenAI Dota Team
year: 2018
venue: arXiv preprint
arxiv: "1812.06162"
summary: Derives the gradient noise scale from the gradient covariance and the loss Hessian, predicts the critical batch size beyond which adding data stops buying progress, and measures it across tasks, finding it grows during training.
review: draft
---

> [!notation]
> - $G$ — the true gradient of the loss at the current parameters; $|G|$ is its Euclidean norm.
> - $\mathcal{B}_{\mathrm{noise}}$ — the gradient noise scale, Equation 2.8 of the source.
> - $\mathcal{B}_{\mathrm{simple}}$ — the simplified noise scale, Equation 2.9 of the source.
> - $\mathcal{B}_{\mathrm{crit}}$ — the critical batch size, Equation 2.12 of the source.

## What it shows

The gradient noise scale, $\mathcal{B}_{\mathrm{noise}}=\operatorname{tr}(H\Sigma)/(G^{\top}HG)$, with $H$ the Hessian of the loss and $\Sigma$ the covariance of the per-example gradient over the data distribution (the source writes it with the same symbol the wiki reserves for the covariance of the inputs), is the batch size at which the progress of one gradient step halves, and the critical batch size — the batch size beyond which adding data stops buying progress — sits at this scale (Section 2.3, Equation 2.12). Below it, increasing the batch size speeds training up almost linearly; above it, increasing the batch size spends compute without shortening training (Section 2.2). The simplified noise scale, $\mathcal{B}_{\mathrm{simple}}=\operatorname{tr}(\Sigma)/|G|^{2}$, which drops the Hessian, predicts the critical batch size to the order of magnitude across the tasks measured, from MNIST to Dota 5v5 (Section 3, Figure 4), and both scales typically grow over the course of a training run, with the critical batch size rising by an order of magnitude or more (Section 3.1).

## Limits

The derivation is local: it says how to improve the loss on the next step, not a guarantee of global progress, and the authors name six caveats in Section 2.4: short-horizon bias, poor conditioning, the error of the simplified noise scale when the Hessian is not well conditioned, the assumption that the learning rate is tuned, the quadratic approximation, and that the account says nothing about generalization. The noise scale is measured from the norms of the gradient at two batch sizes, before and after averaging between devices, so it describes a trajectory rather than the loss at a point. The measurements cover small and large supervised models, reinforcement learning agents and a generative model; nothing here is a theorem about a fixed algorithm on a fixed problem.
