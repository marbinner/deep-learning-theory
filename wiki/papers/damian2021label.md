---
type: paper
title: "Label Noise SGD Provably Prefers Flat Global Minimizers"
authors: [Alex Damian, Tengyu Ma, Jason D. Lee]
year: 2021
venue: "Advances in Neural Information Processing Systems 34 (NeurIPS 2021)"
arxiv: "2106.06530"
doi: 10.48550/arXiv.2106.06530
summary: Proves that SGD with fresh label noise converges to a stationary point of the training loss plus a regularizer that penalizes sharp minima, and that it escapes poor zero-training-error minima on CIFAR-10.
review: draft
---

## What it shows

- For a smooth model and the squared loss, SGD that adds fresh zero-mean label noise at every step follows a regularized loss $L(\theta)+\lambda R(\theta)$, with $\lambda=\eta\sigma^{2}/B$ and $R(\theta)=-\frac{1}{2\eta}\operatorname{tr}\log(1-\frac{\eta}{2}\nabla^{2}L(\theta))$, under a learning rate below the stability threshold, a Kurdyka–Łojasiewicz condition near the global minima, and an initialization near a global minimizer of small loss (Theorem 1).
- The regularizer penalizes large eigenvalues of the Hessian more than small ones, and its strength grows with the learning rate and the label-noise variance and falls with the batch size.
- Versions of the result hold for classification with label flipping and a general loss (Theorem 2), for SGD with heavy-ball momentum (Lemma 4), and for arbitrary gradient-noise covariances (Proposition 5).
- On CIFAR-10 with ResNet18 and 20% label flipping, label noise SGD escapes two zero-training-loss initializers that generalize poorly and reaches flatter minima with higher test accuracy (Section 4, Figure 3).

## Limits

- The guarantee is local to a neighborhood of a global minimizer of small loss, and the paper's notion of an approximate stationary point is weaker than first-order stationarity of the rescaled regularized loss (Section 2.3 and Appendix A).
- The smoothness assumption excludes an unsmoothed ReLU activation (Appendix A); the Kurdyka–Łojasiewicz condition can give an arbitrarily slow rate as its exponent tends to zero.
- The connection to generalization through the all-layer margin is stated informally, with higher-order terms discarded (Section 6.2).
- The analysis does not cover learning rates at or above $2/\ell$, the edge of stability (Appendix A).