---
type: paper
title: "Generative Adversarial Networks (NIPS 2014)"
authors: [Ian J. Goodfellow, Jean Pouget-Abadie, Mehdi Mirza, Bing Xu, David Warde-Farley, Sherjil Ozair, Aaron Courville, Yoshua Bengio]
year: 2014
venue: "Advances in Neural Information Processing Systems 27 (NIPS 2014)"
arxiv: "1406.2661"
summary: Introduces the adversarial framework of a generator trained against a discriminator, proves that its global optimum is the data distribution, and shows that with an optimal discriminator its value is the Jensen–Shannon divergence.
review: draft
---

## What it shows

- The framework: a generator maps a noise vector to a sample, a discriminator estimates the probability that a sample is real, and the two are trained on the minimax game of Eq. (1) (Section 3).
- For a fixed generator, the discriminator that maximizes the game is the ratio of the data density to the sum of the two densities (Proposition 1).
- The global minimum of the game over the generator is attained if and only if the generator's distribution equals the data distribution, and there the value is $-\log 4$; the value is the Jensen–Shannon divergence up to that constant (Theorem 1).
- A proof that alternating the two updates converges to the optimum in the space of distributions, under the assumption that the generator and the discriminator have enough capacity, that the discriminator reaches its optimum at every step and that the generator's distribution is improved by the update (Proposition 2).

The title above is the arXiv record's, with the venue added to set it apart from the wiki's page on the architecture; the NeurIPS proceedings page lists the paper as "Generative Adversarial Nets".

## Limits

- The theoretical results are stated in a non-parametric setting, in the space of probability density functions with infinite capacity (Section 4). The paper says that a multilayer perceptron parameterization introduces multiple critical points in parameter space and has no theoretical guarantee (Section 4.2).
- The convergence proposition assumes that the generator and the discriminator have enough capacity, that the discriminator is optimal at every step and that the generator's update improves the criterion; none of these is a property of the algorithm that is run on finite data.
- The experiments compare Parzen-window log-likelihoods on MNIST, TFD and CIFAR-10, and the authors say that the estimate has high variance and does not perform well in high dimensions (Section 5).
