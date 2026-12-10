---
type: result
summary: For the shallow and deep convolutional networks on CIFAR-10, large-batch Adam ends in minima whose neighbourhood loss sharpness is one to two orders of magnitude larger than that of small-batch Adam.
rigor: empirical
provenance: published
source: "[[keskar2016large]]"
locator: "Section 2.2.2, Tables 3 and 4"
assumes: ["[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[Adam]]"]
architectures: ["[[Convolutional networks]]"]
quantity: ["[[Neighborhood loss sharpness (definition)]]"]
about: ["[[Implicit regularization of SGD]]", "[[Flat minima]]"]
review: draft
---

Train the shallow and the deep convolutional network of the paper on CIFAR-10 with the mean cross-entropy loss and [[Adam]], once with batches of 256 examples and once with batches of 10% of the training set, each from five random starting points and until the training loss stops improving. Both regimes reach a high training accuracy, the large-batch solutions reach a lower test accuracy, and the [[Neighborhood loss sharpness (definition)|neighbourhood loss sharpness]] of the large-batch solutions is one to two orders of magnitude larger than that of the small-batch solutions, both in the full parameter space and in a random subspace of dimension 100. The large-batch minima are therefore sharper, not flatter.

```quote
In Tables 3 and 4, we present the values of the sharpness metric (4) for the minimizers of the various problems. Table 3 explores the full-space (i.e., $A=I_{n}$) whereas Table 4 uses a randomly sampled $n\times 100$ dimensional matrix $A$. We report results with two values of $\epsilon$, $(10^{-3},5\cdot 10^{-4})$. In all experiments, we solve the maximization problem in Equation (4) inexactly by applying 10 iterations of L-BFGS-B (Byrd et al., 1995). This limit on the number of iterations was necessitated by the large cost of evaluating the true objective $f$. Both tables show a $1$–$2$ order-of-magnitude difference between the values of our metric for the SB and LB regimes.
```

## Method

The two networks are the paper's $C_{1}$ and $C_{2}$: a shallow and a deep convolutional network on CIFAR-10, trained with the mean cross-entropy loss. The large batch is 10% of the training set and the small batch is 256 examples; both use Adam. Each configuration is run five times from uniformly distributed random starting points, and the networks are trained without a budget until the loss stops improving. The sharpness is Metric 2.1 of the paper: the largest increase of the training loss over a box around the solution, normalised by one plus the loss at the solution and multiplied by 100, computed both in the full space and in a random 100-dimensional subspace, with the box sizes $10^{-3}$ and $5\times10^{-4}$ and 10 iterations of L-BFGS-B for the inner maximisation.

## Remarks

- The paper reports the same difference for its other four networks, on MNIST, TIMIT and CIFAR-100 (Tables 3 and 4), and finds that the sharp minima are steep only in a small subspace, of the order of 5% of the dimensions (Section 2.2.2).
- The optimizer is Adam, not plain SGD; the paper reports that large-batch runs with SGD, Adagrad and adaQN led to similar results (Section 2.2). The statement is therefore about large-batch training with Adam, and its authors do not claim it for every optimizer.
- The sharpness is measured by the paper's neighbourhood metric, not by the largest Hessian eigenvalue, and the two need not rank minima alike ([[Neighborhood loss sharpness (definition)]]).
- The paper states as an open question whether one can prove that large-batch methods typically converge to sharp minimizers; its own evidence is numerical (Section 4).
