---
type: paper
title: "Gradient Descent Maximizes the Margin of Homogeneous Neural Networks"
authors: [Kaifeng Lyu, Jian Li]
year: 2020
venue: International Conference on Learning Representations (ICLR 2020)
arxiv: "1906.05890"
summary: Proves that gradient descent and gradient flow on a homogeneous network with an exponential-tail loss increase a smoothed normalized margin and converge in direction to a KKT point of the maximum-margin problem.
review: draft
---

## What it shows

- For homogeneous networks, including fully connected and convolutional networks with ReLU or LeakyReLU activations and no bias terms, trained with the exponential, logistic or cross-entropy loss, a smoothed normalized margin does not decrease once the training loss is below a threshold.
- Every limit point of the normalized parameters is along a KKT point of the maximum-margin problem that minimizes the parameter norm subject to every training margin being at least one.
- Gives tight rates: the training loss falls as $\Theta(1/(T(\log T)^{2-2/L}))$ and the parameter norm grows as $\Theta((\log T)^{1/L})$, where $L$ is the order of homogeneity.
- Reports experiments on MNIST and CIFAR-10 in which the normalized margin keeps increasing during training.

> [!notation]
> - $T$ — the number of gradient steps, or the time under gradient flow.

## Limits

The convergence is to a KKT point, not in general to a global maximum-margin solution; the paper explains that non-convexity prevents a stronger conclusion without further assumptions. The theory requires homogeneity, so networks with bias terms are not covered, although the experiments include them. The discrete gradient descent theorem assumes a smooth network output, so ReLU networks are covered by the gradient flow results rather than by that theorem.
