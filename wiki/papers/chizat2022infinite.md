---
type: paper
title: "Infinite-width limit of deep linear neural networks"
authors: [Lénaïc Chizat, Maria Colombo, Xavier Fernández-Real, Alessio Figalli]
year: 2024
venue: "Communications on Pure and Applied Mathematics 77(10), 3958-4007"
arxiv: "2211.16980"
doi: "10.1002/cpa.22200"
summary: "Shows that a randomly started linear network with three layers trains, as its width grows, like one infinitely wide linear network with a fixed start, and bounds the error of its predictions by the width."
review: draft
---

## What it shows

The network has three linear layers, one output and two hidden layers of width $m$. Its start is random and scaled in the maximal update parametrization, in which the weights of the last layer are of the order $1/m$. It is trained in all layers by gradient descent, on all data or on batches.

- As the width grows, any fixed number of entries of the weights, up to any fixed step, converge in distribution to an explicit limit, and the vector of the linear predictor converges almost surely (Theorem 2.2 and Definition 3.1). The mean squared distance of this vector from its limit is at most of the order $m^{-1+\varepsilon}$ for every $\varepsilon>0$, with a constant that depends on the number of steps (Eq. (2.16)).
- The limit is gradient descent on an infinitely wide linear network $u^\top(\Lambda+G)Ax$ from one fixed start (Eqs. (2.6) to (2.11)). The weights of the wide network stay random. In the limit they are combinations of independent Gaussian vectors, and for the middle layer of products of two such vectors, with the entries of $A$, $u$ and $G$ as coefficients (Eq. (2.13)). After any number of steps only finitely many of these entries are not zero, so the limit can be computed exactly (Section 2.5).
- Each weight of the middle layer moves by the order $1/m$, which is much less than its size of the order $1/\sqrt m$ at the start. Together these small changes still change the output (Remark (ii) after Theorem 2.2).
- For gradient flow the squared norms of the three layers all change at the same rate, for a finite and for an infinite width (Proposition 5.1). In the infinite network the start is not balanced, because the norm of the middle layer is infinite, so only the change of this norm has a meaning (Section 5.1 and Remark 5.2).
- For the squared loss and gradient flow, the predictor of the limit converges exponentially to the solution of least squares with the smallest Euclidean norm (Theorem 2.3 and Proposition 5.5).

> [!notation]
> - $A$ — the trained weights of the first layer of the infinitely wide network.
> - $u$ — the trained weights of its last layer. The paper writes `B`.
> - $G$ — the trained part of its middle layer, which starts at zero.
> - $\Lambda$ — the part of its middle layer that is not trained: a fixed infinite matrix of zeros and ones that stands for the random start.
> - $\varepsilon$ — any positive number.

## Limits

The networks are linear and have three layers and one output. For more layers the paper derives the limit by formal arguments and says that they can be made rigorous by the same methods (Section 6). Theorem 2.2 needs a bounded second derivative of the loss and inputs with bounded second moments. It is about a fixed number of steps while the width grows, and does not say what happens when both grow together. The scaling of the start and a separate learning rate for each layer are part of the result. The authors remark that the solution with the smallest norm is not a surprising end point, because plain gradient flow on a linear model from zero reaches it as well (after Theorem 2.3). The numbers of the statements are those of the arXiv version.
