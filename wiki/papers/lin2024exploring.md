---
type: paper
title: "Exploring Neural Network Landscapes: Star-Shaped and Geodesic Connectivity"
authors: [Zhanran Lin, Puheng Li, Lei Wu]
year: 2024
arxiv: "2404.06391"
summary: Proves piecewise linear, star-shaped and geodesic connectivity of the global minima manifold of two-layer ReLU teacher-student networks and linear networks.
review: draft
---

## What it shows

- Studies a two-layer ReLU teacher-student model in which the teacher has orthonormal weight vectors, the inputs are uniform on the unit sphere, and the student is a two-layer ReLU network with unit readout and no biases, trained with the squared loss (Section 3, Assumption 5). The global minima manifold is the zero-loss set $\mathcal{M} = \{\theta : \mathcal{R}(\theta)=0\}$.
- Characterizes the global minima manifold exactly (Theorem 6): every student neuron is either zero or a nonzero multiple of one teacher weight vector, and for every teacher direction the student's nonzero coordinates sum to one. Lemma 7 gives the condition for two minima to be linearly connected.
- Proves that any two global minima are 4-piece linearly connected when $m \ge 2q-1$ (Theorem 9), and that for $m>q$ two minima drawn independently and uniformly from $\mathcal{M}$ are 2-piece linearly connected with probability at least $1-q((q^{2}-1)/q^{2})^{m-2q}$ (Theorem 8). It finds a common center linearly connected to $k$ typical minima with probability at least $1-q((q^{k}-1)/q^{k})^{m-kq}$ for $m>q$ (Theorem 10); the paper notes that $m\ge Cq^{k}\log(q/\delta)$ suffices for this probability to exceed $1-\delta$. It finds a center connected by 2-piece linear paths to any $k$ minima when $m\ge kq$ (Theorem 11).
- Bounds the normalized geodesic distance between minima drawn uniformly from $\mathcal{M}$ (Theorem 12) and from a neuron-sparse distribution (Theorem 14), with the upper bound achieved by a two-piece linear path.
- Treats deep linear networks under a realizable linear target (Section 4, Assumption 15): for width $m>2L-1$ any two global minima are 3-piece linearly connected and almost surely 2-piece linearly connected (Theorem 16), and star-shaped linear connectivity holds almost surely (with respect to the Lebesgue measure over $\mathcal{M}^{\otimes r}$) for $r$ minima with width $m>1+r(L-1)$ (Theorem 18).
- Supports the theory with experiments on MNIST and CIFAR-10 for finding centers and estimating geodesic distances (Section 5).

## Limits

The results are about global minima, the zero-loss part of the loss landscape, not about sublevel sets at positive loss. The ReLU results require the teacher-student realizable setting with orthonormal teacher weights, uniform inputs on the unit sphere and a student with a fixed unit readout and no biases; several connectivity statements hold with high probability over uniformly drawn minima rather than for every pair. The linear-network results prove path connectivity of the global minima manifold.

> [!notation]
> - $\mathcal{M}$ — the global minima manifold, the zero-loss set of the student.
> - $\mathcal{R}$ — the population risk of the student network.
> - $q$ — the width of the teacher network, written `M` by the source.
> - $r$ — the number of global minima in the star-shaped connectivity statement for linear networks.
> - $C$ — the constant in the sufficient width condition $m\ge Cq^k\log(q/\delta)$ for high-probability star-shaped connectivity.
> - $\delta$ — the failure probability in that width condition.
