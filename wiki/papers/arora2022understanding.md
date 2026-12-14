---
type: paper
title: "Understanding Gradient Descent on the Edge of Stability in Deep Learning"
authors: [Sanjeev Arora, Zhiyuan Li, Abhishek Panigrahi]
year: 2022
venue: "Proceedings of the 39th International Conference on Machine Learning, PMLR 162:948-1024"
arxiv: "2205.09745"
doi: 10.48550/arXiv.2205.09745
summary: Proves that normalized gradient descent and gradient descent on the square root of a loss enter the edge of stability and follow a flow on the manifold of minimizers that reduces the sharpness.
review: draft
---

## What it shows

- For normalized gradient descent, with step size $\eta/\lVert \nabla \mathcal{L} \rVert$, and for gradient descent on $\sqrt{\mathcal{L}}$ with a constant step size, the paper proves a two-phase behaviour near a manifold of minimizers.
- In the first phase the iterates track gradient flow and approach the manifold; in the second phase they oscillate across it and move along it in a direction that decreases the largest Hessian eigenvalue.
- In the second phase the paper proves that the average stableness over two consecutive steps is at least two, and that the loss oscillates while its two-step average falls.
- The analysis covers a quadratic loss as a warm-up and then a smooth loss whose minimizers form a manifold with a maximal-rank Hessian.

## Limits

- The results concern normalized gradient descent and gradient descent on $\sqrt{\mathcal{L}}$, not gradient descent on $\mathcal{L}$ with a constant step size.
- The proofs add a perturbation of order $\eta^{100}$ at intervals; the paper says the experiments do not need it.
- The analysis assumes a manifold of local minimizers with a positive eigengap and a maximal-rank Hessian.
