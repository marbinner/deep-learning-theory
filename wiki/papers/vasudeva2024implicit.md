---
type: paper
title: "Implicit Bias and Fast Convergence Rates for Self-attention"
authors: [Bhavya Vasudeva, Puneesh Deora, Christos Thrampoulidis]
year: 2024
venue: "Transactions on Machine Learning Research (TMLR)"
arxiv: "2402.05738"
summary: "Gives rates for the implicit bias of gradient descent on a single-head self-attention layer on binary classification: the key-query product converges in direction to the max-margin solution of an attention support vector machine."
review: draft
---

## What it shows

- For a single-head self-attention layer with a linear decoder trained by gradient descent on separable binary-classification data, the direction of the key-query matrix converges to the max-margin solution of an attention support vector machine problem, and the rate of that convergence is made explicit.
- The softmax weight on the optimal token saturates to one and the parameter norm grows; in the joint-training setting of the paper's Section 4 the training loss falls as $\exp(-t^{1/3})$, while in the fixed-decoder setting the loss does not converge to zero.
- The paper states its results for normalized gradient descent and for the Polyak step size, and shows in an appendix that gradient descent with a constant step size converges in direction without a rate; the analysis covers the self-attention model of the paper's Equation (1) and nothing else.

## Limits

- The results are for a single-head self-attention layer with a linear decoder and a separable binary task; multi-head attention, nonlinear heads and non-separable data are outside the analysis.
- The convergence is to a max-margin direction under the source's data conditions (its Assumptions 1 and 2) and the feasibility of (W-SVM), which the paper relates to linear separability by analogy.