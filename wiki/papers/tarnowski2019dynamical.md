---
type: paper
title: "Dynamical Isometry is Achieved in Residual Networks in a Universal Way for any Activation Function"
authors: [Wojciech Tarnowski, Piotr Warchoł, Stanisław Jastrzębski, Jacek Tabor, Maciej A. Nowak]
year: 2019
venue: "Proceedings of the Twenty-Second International Conference on Artificial Intelligence and Statistics, PMLR 89, 2221-2230"
arxiv: "1809.08848"
summary: Shows that residual networks achieve dynamical isometry for any activation function, with a universal formula for the input-output Jacobian spectrum at initialization in the large-depth limit that depends on one cumulant.
review: draft
---

> [!notation]
> - $c$ — the effective cumulant, $\frac{1}{L}\sum_{l=1}^L c_2^{(l)}$, the single parameter the limiting spectrum of the squared singular values of the input-output Jacobian depends on.
> - $c_2^{(l)}$ — the second cumulant of layer $l$, $\sigma_W^2 \langle (\varphi'(h))^2 \rangle_l$, the mean squared derivative of the activation at the layer's pre-activations.
> - $J$ — the input-output Jacobian of the residual network at initialization.
> - $h$ — the pre-activation of a unit at a layer, a Gaussian variable of variance $q^{(l)}$ in the signal-propagation recursion (which, for ResNets, has no non-trivial fixed point: its Appendix B).
> - $q^{(l)}$ — the variance of the pre-activations at layer $l$ in the signal-propagation recursion.

## What it shows

- In a deep residual network whose weights are biunitarily invariant (Gaussian or scaled orthogonal), with the weight matrices rescaled by $1/L$, the singular value spectrum of the [[Input-output Jacobian]] at initialization is universal in the large-depth limit: it is given by one equation that does not depend on the activation function, the number of blocks or the weight distribution beyond one parameter.
- The derivation is in the language of free probability: the recursion for the Green's function of the layer factors, with the R-transform additive under free sums and the S-transform multiplicative under free products, gives a closed equation for the limit spectral density of $J J^\top$ (Eq. (25)).
- The spectrum depends on the activation and the depth only through the effective cumulant $c$: at fixed $c$, networks with different activations (ReLU, tanh, hard tanh, sigmoid, SeLU, leaky ReLU) and different numbers of blocks ($L = 10, 20$) show the same empirical spectrum in experiments.
- Dynamical isometry, that every singular value of $J$ is close to one, is achievable in residual networks for any activation function by tuning $\sigma_W$ so that $c = 0.125$; the paper's own contrast is with fully connected networks in general, "in contrast to fully connected networks, can achieve dynamical isometry for many different activation functions".

## Limits

- The universality is in the large-depth limit at $1/L$ rescaling of the weights and for biunitarily invariant weight ensembles; finite-depth deviations and non-invariant ensembles are not covered by the formula.
- The claim "dynamical isometry is achievable" is about the spectrum at initialization, not about trainability: the paper's experiments show the spectrum is achieved, and its learning comparisons are across activation functions within the residual architecture, empirical and within this architecture (Section IV.2).
- The paper is a conference proceedings paper (AISTATS 2019, PMLR 89); the full derivations are in its appendices.