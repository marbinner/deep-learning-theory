---
type: paper
title: "Learning reveals invisible structure in low-rank RNNs"
authors: [Yoav Ger, Omri Barak]
year: 2026
venue: "Advances in Neural Information Processing Systems (NeurIPS 2026)"
arxiv: "2605.04115"
summary: Writes gradient flow on a rank-one recurrent network as a closed system of ten overlaps between its weight vectors, of which six do not enter the loss but steer how it falls.
review: draft
---

## What it shows

- In a linear recurrent rate network with rank-one connectivity, one input and one output, the loss depends on four overlaps of the four weight vectors. Gradient flow closes on these and on the other six inner products, at every number of neurons (Section 3 and Appendix A.2).
- Two networks with the same four overlaps compute the same function, and training can separate them if the other six differ (Section 4.1, a simulation).
- Under gradient flow the difference of the outer products of the two pairs of vectors is conserved (Section 4.2 and Appendix A.6). In a simulation with two filter tasks, returning to the first task restored all ten overlaps under gradient descent, and not with label noise or with Adam (Figures 3, 7 and 8).
- For the error function as activation, and in the limit of many neurons with jointly Gaussian weight components, the same ten overlaps close, and seven of them enter the loss (Section 5 and Appendix B).
- For a rank-two linear network there are 21 overlaps, and in general their number grows with the square of the rank (Appendix D).

## Limits

The connectivity is trained through its low-rank factors and not as a full matrix. Training is gradient flow. The nonlinear result needs the weight components to stay Gaussian, which gradient descent does not guarantee; the paper reports that the theory fails for a larger learning rate and for Adam (Appendix B.4.1).
