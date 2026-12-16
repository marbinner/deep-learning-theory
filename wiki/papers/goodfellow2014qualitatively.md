---
type: paper
title: "Qualitatively characterizing neural network optimization problems"
authors: [Ian J. Goodfellow, Oriol Vinyals, Andrew M. Saxe]
year: 2015
venue: "International Conference on Learning Representations (ICLR) 2015"
arxiv: "1412.6544"
summary: Introduces linear interpolation between initialization and trained parameters as a probe of the loss landscape, and reports that seven models descend smoothly and monotonically along it.
review: draft
---

> [!notation]
> - $\alpha$ — the coefficient of the linear interpolation between initialization and trained parameters.

## What it shows

- Introduces the linear-path experiment: evaluate the training loss at parameters $\theta_\alpha = (1-\alpha)\theta_0 + \alpha\theta_1$ along the line from initialization $\theta_i$ to the trained parameters $\theta_f$, and reports that for seven trained models the objective is approximately convex along the line and decreases smoothly and monotonically, up to the resolution of the experiments, while noting a shallow barrier near initialization for a convolutional maxout network and a secondary high-error local minimum for an MP-DBM within the linear interpolation that SGD avoided (Section 2, Sections 3 to 5, and Appendices B and C).
- Reports the same qualitative behavior for feed-forward networks with maxout, ReLU and sigmoid activations on MNIST, a convolutional maxout network on CIFAR-10, an MP-DBM, an LSTM on Penn Treebank, and a deep linear model (Sections 3 to 5). For the deep linear model $y = w_1 w_2 x$ fitted to $1$ at $x = 1$ with mean squared error, the interpolation shows a flattening near the origin and a single minimum, with a high-cost barrier only between two different global solutions (Section 5).
- Finds that interpolation between two independently trained solutions contains a barrier, while interpolation from a random point to a solution encounters no local minimum other than that solution (Section 3, Figures 5 and 10).

## Limits

The paper is empirical and qualitative. Its seven models were chosen because they perform well on their benchmarks, and the authors say more work is needed to decide whether the result means that SGD never encounters obstacles or that SGD works well only when it does not; the appendix reports an obstacle outside the primary line for the adversarially trained maxout network and a local minimum or high-dimensional saddle within the primary 1-D subspace for the MP-DBM that SGD passed far around (Section 4, Appendix C). The experiments use training loss, and the authors note that stochastic gradient updates act on unbiased stochastic approximations whose structure may differ from the full loss (Section 1).
