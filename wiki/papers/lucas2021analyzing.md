---
type: paper
title: "Analyzing Monotonic Linear Interpolation in Neural Network Loss Landscapes"
authors: [James Lucas, Juhan Bae, Michael R. Zhang, Stanislav Fort, Richard Zemel, Roger Grosse]
year: 2021
venue: arXiv preprint
arxiv: "2104.11044"
summary: Studies when the loss along the line from initialization to trained parameters decreases monotonically, proves sufficient conditions from curve geometry and width, and shows large learning rates, Adam and batch normalization can break it.
review: draft
---

> [!notation]
> - $\alpha$ — the coefficient of the linear interpolation between initialization and trained parameters.
> - $\Delta$ — the bound on the increase of the loss along the interpolation in the source's $\Delta$-monotonicity condition.

## What it shows

- Defines the monotonic linear interpolation (MLI) property (Eq. (1)) and the measured non-monotonicity $\Delta$ (Definition 1) in Section 3; Definition 2 defines the Gauss length.
- Finds across MNIST, Fashion-MNIST, CIFAR-10 and CIFAR-100 experiments that MLI persists for most standard settings but fails regularly with large learning rates, adaptive optimizers such as Adam, and batch normalization; for MNIST and Fashion-MNIST classifiers, 71% of configurations with SGD learning rate 1.0 were non-monotonic (Table 1), and Adam-trained models on CIFAR violated MLI 3.2 times more often than SGD models (Section 4.1.1).
- Proves that a smooth curve in output space ending at the target and with Gauss length less than $\pi/2$ has monotonically decreasing squared loss (Theorem 3, Appendix A), and derives sufficient conditions for two-layer linear models and almost-sure MLI under the tabula rasa assumptions (Appendix A.1).
- Proves that sufficiently wide fully connected networks trained by gradient descent with a sufficiently small learning rate satisfy MLI with high probability (Theorem 8, Appendix D.1), and studies a noisy quadratic model in which the probability of monotonic interpolation depends on the learning rate (Appendix D.2).
- Reports that weight distance and average Gauss length correlate with non-monotonicity across settings, with a power-law relation between them, and that interpolation from unrelated random initializations to the same optimum shows the same monotonic or non-monotonic behavior (Sections 4.2 and 4.3).

## Limits

The theoretical results are sufficient conditions or concern lazy training and a quadratic model; the converse of the Gauss-length theorem fails (Appendix A). The empirical non-monotonicity statistics are over a discretization of $\alpha$ into 50 steps and mostly report training loss, and the paper does not identify a clear relation between MLI and generalization (Appendix C.1 and C.13). The paper writes the parameters as $\theta$, the loss as $\mathcal{L}$, and the training examples as $n$ in some places, while the dataset is also called $\mathcal{D}$.
