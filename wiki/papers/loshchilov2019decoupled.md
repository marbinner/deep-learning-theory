---
type: paper
title: "Decoupled Weight Decay Regularization"
authors: ["Ilya Loshchilov", "Frank Hutter"]
year: 2019
venue: "International Conference on Learning Representations (ICLR)"
arxiv: "1711.05101"
summary: Shows that L2 regularization and weight decay differ for adaptive gradient methods, and proposes decoupling the weight decay from the adaptive update, which gives AdamW.
review: draft
---

## What it shows

- **Weight decay and L2 regularization agree for stochastic gradient descent and not for adaptive methods** (Proposition 1 and Proposition 2, Section 2): with standard SGD, decaying the parameters by a fixed factor at each step is the same as adding a quadratic penalty to the loss, the penalty's coefficient divided by the learning rate; for an adaptive method whose preconditioner is not a multiple of the identity, no such penalty gives the same iterates.
- **AdamW** (Algorithm 2, Section 2): decoupling the decay from the gradient-based update means applying the decay to the parameters directly, after the adaptive step, rather than adding the gradient of a penalty to the gradient of the loss. The source reports that this decouples the best weight decay from the learning rate and improves generalization on image classification.

## Limits

- The equivalence and inequivalence are stated for the idealized update rules; the source notes that its Proposition 3 on a fixed preconditioner does not apply directly to practical adaptive methods, whose preconditioner changes at every step.
- The empirical comparison is on image classification with convolutional networks; the paper does not make a claim about language models or about other architectures.
- The source's Algorithm 2 also carries a schedule multiplier for the learning rate, which can be fixed, decayed, or used for warm restarts; the definition of AdamW on this wiki takes it to be one.
