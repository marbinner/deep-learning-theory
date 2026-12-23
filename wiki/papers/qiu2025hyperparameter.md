---
type: paper
title: "Hyperparameter Transfer Enables Consistent Gains of Matrix-Preconditioned Optimizers Across Scales"
authors: [Shikai Qiu, Zixi Chen, Hoang Phan, Qi Lei, Andrew Gordon Wilson]
year: 2025
venue: "Advances in Neural Information Processing Systems 38 (NeurIPS 2025)"
arxiv: "2512.05620"
summary: "Derives how the learning rate and the weight decay of Shampoo, SOAP and Muon should change with the width and depth of a network, and shows that a step of Shampoo is a sum of few products with factors from inner products."
review: draft
---

## What it shows

- **A step of Shampoo from inner products** (Appendix B.10). The gradient of a matrix for a batch of $B$ examples is $\frac1B\Delta Z^\top$, with the derivatives at the outputs and the inputs as columns. One step of Shampoo without accumulation is $\frac1B\Delta MZ^\top$ with a $B\times B$ matrix $M$. This matrix depends only on the inner products $\Delta^\top\Delta$ and $Z^\top Z$ and on the constants of the rule. So the step is a sum of the $B^2$ products of one derivative and one input. The authors say that a similar construction applies to Muon and to the accumulation over steps.
- So these rules can be written as [[yang2023tensor|tensor programs]], and limits for growing width exist.
- **Hyperparameters.** The abstract says that scaling the learning rate by the rules of the maximal update parametrization improves the transfer from small to large networks, and that a weight decay in proportion to one over the width is nearly optimal in the experiments.

## Limits

- The computation in Appendix B.10 is written for one step. The case of several steps is only named.
- What is said here was read in version 2 on arXiv, of January 2026: the abstract and Appendix B.10. The experiments were not read for this note.

> [!notation]
> - $\Delta$, $Z$ — the matrices whose columns are the derivatives at the outputs and the inputs for the examples of the batch; the paper writes `X` for $Z$.
> - $M$ — the matrix of the factors.
