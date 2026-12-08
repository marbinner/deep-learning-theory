---
type: paper
title: "Neural tangent kernel: Convergence and generalization in neural networks"
authors: [Arthur Jacot, Franck Gabriel, Clément Hongler]
year: 2018
venue: Advances in Neural Information Processing Systems 31, 8571–8580
arxiv: "1806.07572"
summary: Shows that in the infinite-width limit the neural tangent kernel is deterministic and constant during training, and that the output functions at initialization are Gaussian processes.
review: draft
---

## What it shows

- Shows in Proposition 1 that, at initialization and in the limit as the widths of the hidden layers go to infinity, the output functions of a fully connected network tend to independent centred Gaussian processes whose covariance $\Sigma^{(L)}$ is given by the recursion of Section 4.1.
- Shows in Theorem 1 that the neural tangent kernel converges in probability to a deterministic kernel whose recursion, in Section 4.1, adds the covariance $\Sigma^{(L+1)}$ at each layer.
- Shows in Theorem 2 that this limiting kernel stays constant during training, so that gradient descent on the squared loss follows kernel gradient descent in the infinite-width limit.
- Explains in Remark 4 that $\Sigma^{(L+1)}$ in the recursion is the part of the limit due to learning in the last layer, and the other term is the part due to the lower layers.

## Limits

- The results are for fully connected networks with a Lipschitz, twice differentiable nonlinearity with bounded second derivative, and for widths going to infinity.
- The paper is about training by gradient descent; its Gaussian process statement is the statement about the functions at initialization.