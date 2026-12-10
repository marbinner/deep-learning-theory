---
type: paper
title: "Error bounds for approximations with deep ReLU networks"
authors: [Dmitry Yarotsky]
year: 2017
venue: Neural Networks 94, 103–114
arxiv: "1610.01145"
doi: 10.1016/j.neunet.2017.07.002
summary: Proves upper and lower bounds on the number of weights a ReLU network needs to approximate a Sobolev-smooth target to a given accuracy, and compares deep with fixed-depth networks.
review: draft
---

## What it shows

- An upper bound: a ReLU architecture whose depth grows logarithmically in the inverse accuracy and whose number of weights grows as the inverse accuracy to the power of the dimension over the order of smoothness times a logarithm of the inverse accuracy approximates every function in the unit ball of a Sobolev space of order s with uniform error at most the accuracy (Theorem 1).
- Lower bounds under three different notions of what may depend on the target: at least a constant times the inverse accuracy to the power of the dimension over the order of smoothness when the weights are a continuous function of the target (Theorem 3, quoting an earlier paper), a weaker bound of the same form for one fixed architecture with arbitrary weight selection (Theorem 4a), and nearly the strong bound again when the depth grows logarithmically in the inverse accuracy (Theorem 4b).
- A lower bound for adaptive architectures: some function in the Sobolev space has approximation complexity that falls more slowly than the inverse accuracy to the power of the dimension over nine times the order of smoothness (Theorem 5).
- A depth separation in rates: a nonlinear twice differentiable function approximated by a network of fixed depth needs a number of weights that grows as the inverse accuracy to the power one over twice ($L - 2$), with $L$ the depth (Theorem 6), so unbounded depth is asymptotically more efficient for the smooth targets of Theorem 1 when the dimension over the order of smoothness is below that power.
- For one dimension and Lipschitz targets, an adaptive depth-6 architecture reaches a number of weights of order the inverse accuracy divided by a logarithm of the inverse accuracy, which is below the continuous-selection lower bound of Theorem 3 (Theorem 2).

## Limits

The bounds are about existence of weights for a target, not about what training finds. The upper bound of Theorem 1 holds for the uniform error on the cube $[0,1]^d$ and for targets in a Sobolev unit ball; it does not cover targets with structure that a network exploits beyond smoothness. The lower bounds differ by what they assume about the dependence of the weights on the target, and the paper keeps them apart rather than stating one unconditional bound. The paper notes that its Sobolev setting ignores the symmetries and hierarchical structure of real data (Section 5).
