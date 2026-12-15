---
type: result
aliases: ["The Kullback-Leibler divergence from the input distribution increases monotonically with depth in both a random deep network and the decimation renormalization group of the Ising model"]
summary: The Kullback-Leibler divergence between the distribution at a layer of a deep network and the input distribution increases monotonically with depth in both a random network and the decimation renormalization group of the Ising model.
rigor: empirical
provenance: published
source: "[[erdmenger2022]]"
locator: "Sections 2, 3 and 4"
assumes: ["[[Nearest-neighbour Ising model]]", "[[Gaussian initialization of a fully connected network]]", "[[MNIST]]", "[[CIFAR-10]]"]
unreported: [objective, algorithm]
frameworks: ["[[Renormalization group and deep learning]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Renormalization group and deep learning]]"]
review: draft
---

Compute the Kullback-Leibler divergence between the distribution at a step of the flow and the distribution at the input, for two systems. On one side, the decimation renormalization group of the one- and two-dimensional [[Nearest-neighbour Ising model]]: at each step, marginalize over a subset of the spins and track the divergence of the coarse-grained distribution from the initial fine-grained one. On the other, a fully connected feedforward network with tanh activations, of arbitrary depth, whose weights and biases are drawn independently from fixed Gaussians at initialization; the divergence is computed in the large-width limit in which each layer is described by a Gaussian, and the network is evaluated on samples of the MNIST and CIFAR-10 datasets. In the one-dimensional decimation, in the two-dimensional decimation for couplings at or below the critical one, and in the random network the divergence increases monotonically with the number of steps or layers and approaches a parameter-dependent asymptotic value that depends on the couplings of the spin system and on the variance of the Gaussian weight distribution of the network; the behaviour is qualitatively identical in the systems the paper computes, and the two-dimensional computation breaks down at strong coupling, where the divergence becomes non-monotonic and unphysical. The divergence is insensitive to the phase structure of either system: it shows no qualitative change across the critical point of the Ising model or of the network, so it does not locate the critical point. After training the network on MNIST and CIFAR-10, the asymptotic value increases, with no qualitative change in the shape of the curve; the increase is relatively small and roughly constant for MNIST, and larger and more varied for CIFAR-10.

```quote
We investigate the analogy between the renormalization group (RG) and deep neural networks, wherein subsequent layers of neurons are analogous to successive steps along the RG. In particular, we quantify the flow of information by explicitly computing the relative entropy or Kullback-Leibler divergence in both the one- and two-dimensional Ising models under decimation RG, as well as in a feedforward neural network as a function of depth. We observe qualitatively identical behavior characterized by the monotonic increase to a parameter-dependent asymptotic value.
```

> [!notation]
> - $N$ — the number of sites of the square lattice of the two-dimensional Ising model on which the divergence is computed; in the large-width limit of the network this is the width of a layer, which the source takes to infinity. The source uses `N` for both, and its `σ_w²` and `σ_b²` are the variances $\sigma_w^2$ and $\sigma_b^2$ of the Gaussian weight and bias distributions at initialization.

## Method

For the Ising models the divergence is computed exactly in the one-dimensional case and by an approximation in the two-dimensional case, which breaks down at strong coupling, where the divergence becomes non-monotonic and unphysical (Section 2). For the network, the divergence is computed recursively in the large-width limit, where each layer is a Gaussian determined by its variance (Section 3.1); the network is fully connected with tanh activations, with weights and biases drawn independently from Gaussians of variances $\sigma_w^2$ and $\sigma_b^2$ (Section 3), and is evaluated on MNIST and on CIFAR-10 converted to greyscale, with widths $784$ and $1024$ and no optimizer (Section 3.2). The asymptotic value is fitted by an exponential approach to a plateau (Section 3.2).

## Remarks

- The computation for the two-dimensional Ising model is an approximation that breaks down at strong coupling, where the divergence becomes non-monotonic and unphysical (Section 2); the monotone behaviour is stated where the expressions are valid.
- The network is fully connected with tanh activations and Gaussian weights at initialization, and the divergence is computed in the large-width limit in which each layer is a Gaussian, so the result probes the collective behaviour of a layer and not the correlations of individual neurons (Sections 3 and 4).
- The divergence is insensitive to the phase structure of either system and does not locate the critical point (Section 4); the monotone increase is a statement about information loss along the flow, not about which features are relevant.
- The result bears on the conjecture [[Deep networks implement a generalized renormalization group]] as a shared monotone behaviour of the decimation renormalization group and of a random deep network: both lose information monotonically with depth, to an asymptotic value set by the parameters of the system. It does not say that the layers of a trained network compute the coarse-graining of the renormalization group, and so does not settle the conjecture.