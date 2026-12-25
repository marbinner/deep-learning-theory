---
type: paper
title: "Saddle-to-Saddle Dynamics in Deep ReLU Networks: Low-Rank Bias in the First Saddle Escape"
authors: ["Ioannis Bantzis", "James B. Simon", "Arthur Jacot"]
year: 2025
venue: "International Conference on Learning Representations (ICLR) 2026"
arxiv: "2505.21722"
summary: "Describes the directions along which a deep ReLU network with small weights leaves the origin and how fast, and proves that in the fastest of them the deeper layers have nearly rank one."
review: draft
---

## What it shows

The network is fully connected with $L$ layers, ReLU units and no biases. Near the origin its loss is, up to a constant and terms of higher order, a function that is homogeneous of degree $L$ in the weights, the *localized loss*.

- **Definition 2.1**: an escape direction is a point of the sphere of radius $\sqrt L$ at which the gradient of the localized loss is $-s$ times the point itself, with $s\ge0$. The number $s$ is its escape speed. An optimal escape direction has the largest speed, and it minimizes the localized loss on the sphere.
- **Proposition 2.2**: a gradient flow on the localized loss that starts in an escape direction keeps the direction. For $L>2$ its norm obeys $\lVert\theta_t\rVert^{-(L-2)}=\lVert\theta_0\rVert^{-(L-2)}-(L-2)Ls\,t$, so it becomes infinite at a finite time that grows as the power $-(L-2)$ of the norm at the start. For $L=2$ it grows as $\exp(2st)$. The approximation of the loss holds until the outputs reach a fixed size, and the formula bounds this escape time from below.
- The optimal speed does not fall with the depth (Proposition 3.2).
- **Theorem 3.1**: in an optimal escape direction the weights and the activations of layer $l$ are nearly of rank one for large $l$. Their second singular value is at most of the order $l^{-1/4}$ relative to the first. The ReLU changes little there.
- The first layers can be of higher rank. For eight points on a circle and three layers, a direction whose first layer has rank two is faster than every direction in which all layers have rank one (Example 1).

> [!notation]
> - $s$ — the speed of an escape direction.

## Limits

- The results end at the first escape. That later saddles follow with a rising bottleneck rank is a conjecture (Section 5).
- That the weights align with an escape direction while they are small is assumed or argued briefly, and that wide networks find the optimal one is a hypothesis with small experiments (Sections 2.2, 4.1 and 5).
- There is no weight decay.
- The formula of Proposition 2.2 fits a speed that is measured on the unit sphere: the proof in Appendix A.3 sets the localized loss to $-s$ at the vector of norm one. With the speed of Definition 2.1, which belongs to the radius $\sqrt L$, the factor $Ls$ becomes $L^{1-L/2}s$, and the exponent for $L=2$ becomes $st$. The power law in the norm at the start is the same.
