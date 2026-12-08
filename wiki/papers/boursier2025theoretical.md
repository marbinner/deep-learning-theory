---
type: paper
title: "A Theoretical Framework for Grokking: Interpolation followed by Riemannian Norm Minimisation"
authors: [Etienne Boursier, Scott Pesme, Radu-Alexandru Dragomir]
year: 2025
venue: "NeurIPS 2025"
arxiv: "2505.20172"
doi: 10.48550/arXiv.2505.20172
summary: Proves that gradient flow with small weight decay has two phases, fast convergence to a stationary manifold followed by a slow Riemannian flow that reduces the parameter norm, and proposes this as an explanation of grokking.
review: draft
---

## What it shows

- For a smooth training objective $\mathcal{L}$ on $\mathbb{R}^{p}$ whose unregularised gradient flow is bounded, and under a Morse–Bott condition on the set of stationary points, the gradient flow of $\mathcal{L}(\theta) + \frac{\lambda}{2}\lVert \theta \rVert^2$ has two phases as $\lambda \to 0$. On every finite time interval it converges uniformly to the unregularised flow, which reaches a stationary manifold (Proposition 1).
- After a time of order $1/\lambda$, the trajectory drifts slowly along that manifold, and the rescaled trajectory converges to the Riemannian gradient flow that decreases the squared Euclidean norm of the parameters (Proposition 2 and Equation (6)).
- The limit points of the regularised flow as $\lambda \to 0$ lie among the KKT points of minimising the norm over the stationary manifold, and the limit is a particular minimiser when the slow flow converges to a strict local minimum (Propositions 3 and 4).
- The authors present this as an optimization-level explanation of grokking: the first phase fits the data with large weights, and the second slowly reduces the norm, which they argue correlates with better generalization. They illustrate it on linear regression, matrix completion, a two-layer ReLU network and diagonal linear networks (Section 5).

## Limits

The result is about the optimization trajectory, not about test error: it does not by itself imply that the norm reduction improves generalization on held-out data (Section 1, "Link with the grokking phenomenon"). It holds in the limit $\lambda \to 0$ and assumes a smooth objective with a bounded unregularised flow and a stationary manifold with a positive Hessian gap; classification settings where the unregularised flow diverges are excluded. The empirical validation uses synthetic regression tasks, not the algorithmic classification tasks on which grokking was first reported.
