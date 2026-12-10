---
type: paper
title: "Three Factors Influencing Minima in SGD"
authors: [Stanisław Jastrzębski, Zachary Kenton, Devansh Arpit, Nicolas Ballas, Asja Fischer, Yoshua Bengio, Amos Storkey]
year: 2017
venue: "Artificial Neural Networks and Machine Learning (ICANN) 2018"
arxiv: "1711.04623"
doi: 10.48550/arXiv.1711.04623
summary: Derives from a stochastic differential equation that the ratio of learning rate to batch size sets the width of the minima SGD finds, and reports that a higher ratio gives flatter minima and better generalization.
review: draft
---

> [!notation]
> - $T$ — the temperature of the Gibbs–Boltzmann distribution.

## What it shows

- SGD is a discretization of a stochastic differential equation in which the learning rate and the batch size appear only through the ratio $\eta/B$, so runs with the same ratio follow the same dynamics on an epoch time axis, as long as the discretization stays valid (Section 2.1). The paper verifies this on VGG11 and ResNet56 on CIFAR-10, comparing cyclic learning-rate and batch-size schedules and rescaling the learning rate with the batch size (Section 3.1, Figures 1 and 2).
- Under a quadratic approximation of the loss near a minimum of zero loss, and with the gradient covariance equal to the Hessian, the stationary distribution of the SDE has covariance $\eta/(2B)$ in the Hessian eigenbasis, so the expected training loss is $\eta/(4B)$ times the trace of the Hessian (Section 2.2, Equations 8 and 9). The ratio of the expected loss to the trace of the Hessian is therefore proportional to $\eta/B$.
- With an isotropic gradient covariance, the stationary density is proportional to $\exp(-\mathcal{L}(\theta)/(2T))$, with temperature $T=\eta\sigma^{2}/B$ (Section 2.3, Equations 10 and 11). The Laplace approximation around two minima makes the ratio of the probabilities of ending in them the ratio of the Hessian determinants times the exponential of the loss difference over $2T$, so a higher temperature favours the wider minimum relative to its depth (Equation 12).
- On a grid of learning rates $\eta\in[5\times10^{-3},10^{-1}]$ and batch sizes $B\in[25,1000]$ for 4-layer batch-normalized ReLU MLPs on Fashion-MNIST, a higher $\eta/B$ correlates with a lower largest Hessian eigenvalue, a lower Frobenius norm of the Hessian and better validation accuracy (Section 3.2, Figure 3). A larger ratio also gives better generalization after the network has memorized a training set with 25% or 50% random labels on MNIST (Section 3.4, Figure 6).
- Cyclic schedules that vary the batch size and cyclic schedules that vary the learning rate lead to similar endpoints, both wider than a constant learning rate with the same final noise level (Section 3.3, Table 1).

## Limits

- The relation between the ratio and the width is derived under two assumptions: the loss is a quadratic bowl with minimum at zero loss, and the gradient covariance equals the Hessian. The paper argues the second holds approximately for a realizable probabilistic model (Appendix A), not in general.
- The Gibbs–Boltzmann result assumes an isotropic gradient covariance, a vanishing learning-rate-to-batch-size ratio and equilibration after exponentially long training; the paper calls these assumptions too restrictive to transfer directly to practical training.
- The experiments are measurements of correlation, not of causation: they report that a higher ratio goes with flatter minima and better generalization, on the architectures and datasets named, and the paper notes that the $\eta/B$ scaling breaks down when the learning rate or the batch size is scaled too far (Section 3.5).
