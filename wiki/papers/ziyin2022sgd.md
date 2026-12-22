---
type: paper
title: "SGD with a Constant Large Learning Rate Can Converge to Local Maxima"
authors: ["Liu Ziyin", "Botao Li", "James B. Simon", "Masahito Ueda"]
year: 2022
venue: "International Conference on Learning Representations (ICLR 2022)"
arxiv: "2107.11774"
doi:
summary: "Constructs small loss functions on which stochastic gradient descent with a fixed learning rate converges to a local maximum, leaves a saddle arbitrarily slowly, or prefers a sharp minimum to a flat one."
review: draft
---

The text read here is the fourth arXiv version, from May 2023.

## What it shows

- Proposition 2: take the loss $\frac12\kappa\theta^2$ with one weight $\theta$ and a random curvature $\kappa$ with negative mean, so that $0$ is a maximum of the average loss. Stochastic gradient descent with learning rate $\eta$ converges to $0$ in probability if $\mathbb{E}\log\lvert1-\eta\kappa\rvert<0$. The analysis is of the algorithm itself, with discrete steps. [[Stochastic gradient descent with one noisy curvature converges to a critical point exactly if the mean logarithm of its step factor is negative]] states the later version of this theorem, which has fewer conditions and also the converse.
- Section 5.1: the noise does this because it vanishes at the maximum. For a small enough learning rate the weight leaves the maximum. For a large one it leaves again, because the steps overshoot.
- Proposition 4: on a constructed loss with two weights and four minima, stochastic gradient descent can only converge to the two sharper minima, for a suitable strength of the noise.
- Proposition 5: AMSGrad without momentum can also converge to a local maximum.
- Section 6.3: a network with one hidden neuron, the activation $z^2$ and two contradictory labels. At learning rate $0.001$ all runs reach the global minima, and at $0.1$ all 1000 runs end at the saddle where both weights are zero.

> [!notation]
> - $\kappa$ — the curvature of the loss of one example, a random number.
> - $z$ — the argument of the activation.

## Limits

- The propositions are about one or two weights and losses that were constructed for the purpose. The source calls them "minimal and simplistic toy examples" (Section 7), and leaves open whether larger networks converge to a local maximum in the same way.
