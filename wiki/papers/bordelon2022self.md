---
type: paper
title: "Self-Consistent Dynamical Field Theory of Kernel Evolution in Wide Neural Networks"
authors: [Blake Bordelon, Cengiz Pehlevan]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2205.09653"
summary: Derives a self-consistent dynamical field theory of feature learning in infinite-width networks, in which the kernels of each layer are averages over a single-neuron stochastic process that those same kernels define.
review: draft
---

## What it shows

- Sets up a fully connected network of `L` layers with Gaussian weights of unit variance, the pre-activations of each layer divided by the square root of the width, the output divided by the square root of the width and by a factor `gamma`, and training by gradient flow with learning rate `gamma^2` (Section 2, Eq. (1)).
- Defines the feature kernel and the gradient kernel of each layer as the average inner products of the activations and of the backpropagated signals at two times, and shows that the neural tangent kernel is the sum of their products over the layers (Section 2, Eq. (2)).
- Derives, in the limit of infinite width `N` at fixed `gamma_0 = gamma / sqrt(N)`, a path integral whose saddle-point equations are a self-consistent description: the kernels are averages over a single-neuron stochastic process, and that process is driven by the kernels (Section 3, Eqs. (9) and (10)).
- Shows that the saddle-point equations close in closed form for deep linear networks, as algebraic matrix equations for the kernels of each layer (Section 4.1, Eq. (11)).
- Gives an alternating Monte-Carlo algorithm that solves the saddle-point equations for nonlinear networks, and reports that its predicted loss, pre-activation distributions and kernels agree with trained networks of width up to `N = 2500`, and that the dynamics of convolutional networks is preserved across channel counts at fixed `gamma_0` (Section 4, Figure 1; Section 6, Figure 5).
- Compares the field theory with the static neural tangent kernel, the gradient independence ansatz and leading-order perturbation theory, and reports that only the self-consistent solution stays accurate over a wide range of `gamma_0` (Section 5, Figure 4).

## Limits

- The derivation is heuristic: the authors write that the technique "is not entirely rigorous and relies on heuristic physics techniques" (Section 7).
- It holds for a number of training points `P` and a time grid `T` that stay of order one as the width grows, and the authors say it may break down outside that regime (Section 7).
- Solving it costs time of order `P^3 T^3` in the number of training points and time points, so it is cheaper than a width-`N` network only when `N` is much larger than `P T` (Table 1).
- The comparison with trained networks is an experiment on small subsamples of CIFAR-10 and on two classes of CIFAR, not a proof that the limit describes practice.
