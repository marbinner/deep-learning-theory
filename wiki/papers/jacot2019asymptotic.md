---
type: paper
title: "The asymptotic spectrum of the Hessian of DNN throughout training"
authors: ["Arthur Jacot", "Franck Gabriel", "Clément Hongler"]
year: 2019
venue: arXiv preprint
arxiv: "1910.02875"
summary: Characterizes the limiting moments of the Hessian of a wide network trained by gradient descent, in terms of the neural tangent kernel, and shows that its two parts are asymptotically orthogonal.
review: draft
---

## What it shows

- Decomposes the Hessian of the loss of a fully connected network into a positive semi-definite part whose eigenvalues are given by the weighted kernel principal components of the data with respect to the neural tangent kernel, and a residual part that vanishes as the network converges to a global minimum, and characterizes the limiting moments of both in the limit of infinite width (Theorem 1).
- Shows that the two parts are asymptotically mutually orthogonal: the non-zero eigenvalues of their sum are the union of the non-zero eigenvalues of each part, and their moments add up (Proposition 5).
- For the mean squared error loss, solves the differential equations of the limiting moments explicitly (Corollary 1), and compares the first four moments with a numerical experiment on a finite network trained on MNIST (Figure 1).
- Describes the first two moments of the Hessian at initialization in the mean-field limit, where the neural tangent kernel is not fixed during training (Section 3.3); the behaviour during training there is left as a conjecture.
- Relates the limiting spectrum of the residual part to the neural tangent kernel Gram matrix of the training data (Proposition 1), so that the spectrum of the Hessian around a global minimum is read off the kernel principal components of the data.

## Limits

The width limit is taken sequentially, one layer at a time, and the numerical experiments use rectangular finite-width networks that match the predictions closely but are not the limit itself. The statement for the mean-field limit is at initialization only, and extends the theorem to training only under a conjecture. The paper describes the spectrum of the Hessian; it makes no claim about what the spectrum does to training or generalization.
