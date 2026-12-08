---
type: paper
title: "Topology and Geometry of Half-Rectified Network Optimization"
authors: [C. Daniel Freeman, Joan Bruna]
year: 2017
venue: "International Conference on Learning Representations (ICLR 2017)"
arxiv: "1611.01540"
summary: Proves that single-hidden-layer ReLU networks are asymptotically connected as their width grows, with an explicit bound on the risk increase along a connecting path.
review: draft
---

## What it shows

- If every level set of the loss is connected, every local minimum is global (Proposition 2.1). For deep linear networks with no regularization, and for two-layer linear networks with ridge regularization, the level sets are connected when every hidden width exceeds the smaller of the input and output widths (Proposition 2.2).
- Half-rectified networks are not connected in general. A single-hidden-layer network with two hidden units on data from a mixture of two Gaussians has two parameter vectors of arbitrarily small risk such that every path between them passes through a first-layer matrix of rank one, where the risk is at least $1/2$ (Section 2.3.1).
- The main theorem: for any two parameter vectors of a single-hidden-layer ReLU network with oracle risk at most a level, there is a continuous path between them along which the oracle risk is at most the larger of that level and a gap that depends on the width, the number of units kept in a compressed approximation and an angle by which their directions may move (Theorem 2.4).
- As the width grows, the gap vanishes at the rate $O(m^{-1/d})$ for input dimension $d$, so the level sets become connected at all energy levels (Corollary 2.5).
- Empirically, a dynamic-programming path search connects pairs of trained models for polynomial regression, CNNs on MNIST and CIFAR-10 and an LSTM on PTB; the normalized length of the paths grows as the loss falls (Sections 3 and 4).

## Limits

The theorem is for one hidden layer, for the oracle (population) risk, and for a first layer constrained to the unit ball with an $\ell_1$ penalty on the readout; the bound depends on a compressibility factor of the endpoints. The paper notes that extending it to empirical risk requires reexamining the asymptotic analysis and avoiding the regime where the number of units outgrows the number of samples. The proof constructs a path; it does not show that a training algorithm finds one. Failure of the empirical path search does not certify a disconnection.
