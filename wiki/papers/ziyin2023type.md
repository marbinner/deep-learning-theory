---
type: paper
title: "Type-II Saddles and Probabilistic Stability of Stochastic Gradient Descent"
authors: ["Liu Ziyin", "Botao Li", "Tomer Galanti", "Masahito Ueda"]
year: 2023
venue: "arXiv preprint"
arxiv: "2303.13093"
doi:
summary: "Separates saddles at which the gradient noise vanishes from those at which it does not, and shows that stochastic gradient descent, linearized at a saddle of the first kind, converges to it exactly if a Lyapunov exponent is negative."
review: draft
---

The text read here is the fourth version, from July 2024. The first version had the title "The Probabilistic Stability of Stochastic Gradient Descent".

## What it shows

- Section 3: two types of saddle. At a type-I saddle the gradient noise does not vanish, and it helps training to leave. At a type-II saddle the gradient of every example vanishes in the directions in which the loss does not curve upwards (Definition 1). Symmetries of the parameters, such as the permutation of hidden neurons, produce saddles of the second type.
- Theorem 1: if the noise acts along one direction only, stochastic gradient descent converges to the critical point in probability exactly if the mean logarithm of the factor of one step is negative ([[Stochastic gradient descent with one noisy curvature converges to a critical point exactly if the mean logarithm of its step factor is negative]]).
- Theorem 3: in any number of dimensions, the linearized algorithm converges to the critical point in probability from every start exactly if its largest Lyapunov exponent is negative. The exponent is the average growth of the logarithm of the distance per step, for the worst start. It is assumed not to be zero.
- Theorem 2: the distance to a saddle can tend to zero in probability although its mean does not tend to zero, for almost every start.
- Section 5.3, Proposition 1: for a linear neuron with one input and one output, close to zero weights, the conditions can be worked out. As the learning rate and the data vary, training learns the right sign, learns the wrong sign, collapses to zero weights, or diverges.
- Section 5.4: in ResNet-18 networks on CIFAR-10 with strong label noise, most weights of two large layers vanish at larger learning rates (Figure 7). The best test accuracy is close to the boundary of this region.

## Limits

- The theorems are about the linearized algorithm, in which the matrix that multiplies the distance in each step does not depend on the weights. They do not bound the error of the linearization.
- In more than one dimension the Lyapunov exponent is not computed. The source gives bounds, a sufficient condition and an approximation by diagonal matrices (Section 4.4).
