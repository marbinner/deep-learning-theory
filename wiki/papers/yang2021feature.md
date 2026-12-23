---
type: paper
title: "Feature Learning in Infinite-Width Neural Networks"
authors: ["Greg Yang", "Edward J. Hu"]
year: 2021
venue: "Proceedings of the 38th International Conference on Machine Learning (ICML 2021), PMLR 139:11727-11737"
arxiv: "2011.14522"
summary: Introduces the maximal update parametrization, in which every layer of a wide network is updated by an amount that does not vanish with the width, and classifies which parametrizations learn features in the infinite-width limit.
review: draft
---

## What it shows

- Defines the family of abc-parametrizations, which fixes the scaling of each weight matrix, of its initialization and of the learning rate with the width, and states the standard, neural tangent and mean field parametrizations as members (Section 1, Table 1).
- Proves that a stable abc-parametrization is nontrivial exactly when one of two equations on its exponents holds, and that among nontrivial stable parametrizations those with the exponent `r` equal to zero learn features while those with it positive are in the kernel regime, so that no nontrivial stable parametrization does both (Theorems 3.3, 3.4, 3.6, 3.8, Corollary 3.9). The classification assumes the activation is tanh or a smooth version of ReLU (Assumption 3.1).
- Proves that the standard parametrization admits only a learning rate of order $1/n$ if the logits are to stay bounded, and that at that learning rate it is in the kernel regime (Theorem 4.1).
- Defines the maximal update parametrization and proves that in it every weight matrix is updated maximally and the output layer is also initialized maximally, and that it is the only stable abc-parametrization with this property (Definition 5.1, Theorem 5.6).
- Derives the infinite-width limit of any abc-parametrization by the Tensor Programs technique, and computes the limit of the maximal update parametrization for Word2Vec and for few-shot learning on Omniglot by first-order MAML (Sections 6, 7, 9). On both tasks the feature-learning limit outperforms the neural tangent kernel limit and the finite-width networks approach it from below as the width grows (Tables 2 and 3).
- Shows that for a linear network with one hidden layer in the maximal update parametrization the infinite-width limit is a small linear network. With learning rate $\eta$, input dimension $d$ and output dimension `d_o`, the output at every step converges almost surely to that of a linear network with `d + d_o` hidden units, trained by the same steps from weight matrices that consist of identity and zero blocks (Corollary 6.2 for scalar inputs and outputs, Theorem D.1 in general). The paper calls this start of the small network "diagonal", in contrast to the random start of the wide one (Section 6.1).
- Writes the computation of SGD with three instructions: products with Gaussian matrices, nonlinearities in each coordinate, and averages over the coordinates. The limits follow by keeping track of the vectors and scalars that such a program makes (Section 7).

## Limits

- Corollary 6.2 and Theorem D.1 are limits for a random Gaussian start and a linear activation. They do not say that a network of finite width has the same outputs as the small one.
- The theorems are stated for multilayer perceptrons, with stochastic gradient descent of batch size one and a training time that does not grow with the width (Section 2, "Training Time"). General architectures are described in Appendix C but not proved there in the main text.
- The experiments on Word2Vec and Omniglot use small architectures, so that the infinite-width limit can be computed; the authors say that nonlinear activations and larger depth make the computation grow exponentially with the training time (Section 8, Section 9.1).
- The paper does not claim that a finite-width standard-parametrization network fails to learn features; it says the failure is in the infinite-width limit, and that finite-width networks approach the feature-learning limit from below as the width grows (Section 1, Section 9.2).
- The published proceedings title is "Tensor Programs IV: Feature Learning in Infinite-Width Neural Networks"; the arXiv record used here gives the title above.
