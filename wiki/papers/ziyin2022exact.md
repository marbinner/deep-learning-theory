---
type: paper
title: "Exact Solutions of a Deep Linear Network"
authors: ["Liu Ziyin", "Botao Li", "Xiangming Meng"]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2202.04777"
doi: "10.52202/068431-1775"
summary: "Finds the global minima of a deep linear network with weight decay and random neurons up to one scalar, and shows that with two or more hidden layers the origin is always a local minimum, whatever the data."
review: draft
---

## What it shows

The network is linear, with one output, and is trained on the squared loss with a positive weight decay on every layer. Its hidden units may be multiplied by independent noise, such as dropout.

- Every global minimum has weights of rank one between hidden layers, in a form that is explicit up to one scalar (Theorems 1 and 2).
- **Proposition 2**: with two or more hidden layers, the point at which all weights are zero is a local minimum. The Hessian there is diagonal and positive definite, because the loss without the penalty has no second-order terms at that point. This holds for every positive strength of the weight decay and for all data.
- With one hidden layer it is different. The origin is the global minimum if the product of the two weight decays is at least the squared norm of the correlation of input and label, and otherwise it is a saddle (Theorem 1, Section 4.1).
- **Section 5** draws the consequence: once a deeper network has a global minimum with nonzero weights, for which Theorem 3 gives a sufficient condition, the origin is a local minimum that is not global, and weight decay has created it. The authors argue that a standard initialization can start in its basin when the correlation of input and label is weak. In their runs tanh and ReLU networks with two hidden layers then stay at the trivial solution (Figure 3).

## Limits

- The proofs are for linear networks with a scalar output. The step to nonlinear networks rests on an approximation near the origin and on experiments, and the paper asks to take it with a caveat (Section 5).
- The size of the basin of the origin is an estimate from a lower bound on the weights of the other solutions, and not a theorem. The paper does not say how long training takes to leave the origin, or which strength of the weight decay prevents it from a given start.
- Proposition 2 writes the entries of the Hessian as the strength of the weight decay. The proof in Appendix B.7 has twice the strength, which is right for a penalty without the factor one half, as the paper has it.
