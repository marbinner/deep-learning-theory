---
type: paper
title: "On the Computational Power of Online Gradient Descent"
authors: [Vaggos Chatziafratis, Tim Roughgarden, Joshua R. Wang]
year: 2018
venue: "Proceedings of the Thirty-Second Conference on Learning Theory (COLT 2019), PMLR 99, 624–662"
arxiv: "1807.01280"
summary: "Proves that a sequence of examples can be chosen for which gradient descent on a simple model, such as one ReLU unit with the squared loss, carries out any computation with polynomial space when it takes them one by one, again and again."
review: draft
---

## What it shows

Online gradient descent makes one step on the loss of one example at a time. The examples come in a fixed order, and the sequence is repeated.

- **Training as computation (Theorem 3.1).** For a Boolean circuit whose output is fed back as its input, there is a sequence of examples for a linear classifier with the hinge loss and the labels $-1$ and $1$ with the following property. The circuit reaches a given bit string if and only if a weight vector with a positive first entry occurs in the training from zero. So it is PSPACE-hard to predict such questions about the training.
- **How.** The weights are the memory. A weight of $1$ or $-1$ is a bit, and zero means that the bit is not set. A few examples together compute one gate from weights and write the result into another weight.
- **One ReLU unit and the squared loss (Theorem D.1).** The same holds for a model with one hidden unit. It also holds for one ReLU unit with a trained weight to the output (Theorem D.2).
- **Bias, learning rate, weight decay (Section 5).** The result for the linear classifier can be extended to a bias term, to any fixed learning rate and to a weak penalty on the squared weights.
- **Not for linear regression (Appendix A).** For a loss that is quadratic in the weights each step is an affine map of the weights. A product of such maps is of the same kind, so circuits cannot be encoded in this way, and the weights after many steps can be computed quickly.

## Limits

- The order of the examples does the work. The step on one example undoes or completes what another one did. The paper says nothing about gradient flow on the sum of the losses, where the order plays no role.
- The examples are made for the circuit, and the learning rate is not small.
- What is said here was read in version 2 on arXiv, of February 2019: Sections 1 to 3, 5.1 and 5.2, and Appendices A and D. The tables with the examples were not checked.
