---
type: paper
title: "Explaining neural scaling laws"
authors: [Yasaman Bahri, Ethan Dyer, Jared Kaplan, Jaehoon Lee, Utkarsh Sharma]
year: 2024
venue: "Proceedings of the National Academy of Sciences 121(27), e2311878121"
arxiv: "2102.06701"
doi: 10.1073/pnas.2311878121
summary: Divides neural scaling into variance-limited and resolution-limited regimes, proves the first under smoothness, and derives the second from the data manifold and the kernel spectrum.
review: draft
---

## What it shows

- Two mechanisms produce power laws, giving four regimes: a **variance-limited** regime, in which the finite-size loss approaches its infinite-data or infinite-width limit with a correction of order `1/D` or `1/w`, and a **resolution-limited** regime, in which one of the two is effectively infinite and the loss falls as a power law whose exponent is set by the data.
- The variance-limited correction follows from concentration of the trained network's output together with a smooth loss (Theorem 1), and is derived for gradient descent and stochastic gradient descent with polynomial loss (Appendix C).
- In the resolution-limited regime, if the model and the target and the loss are Lipschitz on a compact `d`-dimensional manifold, the loss is bounded by a constant times `O(D^(-1/d))` with dataset size when the model interpolates its training data (Theorem 2), and by a constant times `O(P^(-1/d))` with the number of parameters when the model agrees with the target at `P` sampled points (Theorem 3).
- In a linear teacher-student model built from random features, the loss scales with dataset size and with the number of features with an exponent equal to the decay exponent of the kernel spectrum, `alpha_D = alpha_P = alpha_K` when the eigenvalues decay as `i^(-(1+alpha_K))`; the dataset and parameter dependences are related by exchanging the projection onto features with the projection onto training points.
- Empirically, the variance-limited dataset-size and width exponents are both one across architectures, datasets, batch sizes and losses; the resolution-limited exponent varies with the data: adding Gaussian noise to the inputs has a pronounced effect on it, while grouping CIFAR-100 classes into broader categories leaves it insensitive to the number; and in teacher-student models the interpolation exponents closely match `4/d` for input dimension `d` (Figure 1b plots `4/alpha_D` against the manifold dimension).

## Limits

- The resolution-limited results are asymptotic bounds, and the paper says that a precise definition of the data manifold is lacking, so the experiments use proxies such as nearest-neighbour distances in a trained network's final embedding (Section 4.1).
- The random-feature derivation applies exactly only in the large-width limit; the authors say that features of finite-depth networks change during training, so feature learning lies outside the theory.
- The measured relation between the exponent and the intrinsic dimension of standard datasets is described as less clear than in the teacher-student models: for a four hidden layer convolutional neural network and a Wide ResNet on standard datasets the relationship is less clear (Figure 1b).
