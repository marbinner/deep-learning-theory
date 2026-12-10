---
type: paper
title: "Infinitely deep neural networks as diffusion processes"
authors: [Stefano Peluchetti, Stefano Favaro]
year: 2020
venue: "International Conference on Artificial Intelligence and Statistics, PMLR 108"
arxiv: "1905.11065"
summary: Proves that identity residual networks whose parameter distributions shrink like the square root of the layer step converge, at initialization, to diffusion processes, and that these limits keep their dependence on the input.
review: draft
---

> [!notation]
> - $\Delta t$ — the step size of the layer, the terminal time divided by the number of layers, in the source's notation.
> - $T$ — the terminal time of the flow.
> - $D$ — the width of the state.
> - $\delta$ — the exponent of the moment condition of the diffusion-limit theorem: the increment has a finite moment of order $2 + \delta$.

## What it shows

- Recalls a diffusion-limit theorem for discrete-time Markov processes (Theorem 2.1, from Nelson 1990): if the conditional mean and variance of the increment converge to the drift and variance of the limit at rate $\Delta t$ and the $(2+\delta)$-th moment is $o(\Delta t)$, the step-wise-constant interpolation of the process converges in law to the weak solution of the limiting stochastic differential equation, under weak uniqueness and non-explosiveness.
- Studies identity residual networks with shallow blocks of one activation inside and one outside at initialization, with layer step $\Delta t = T/L$ and parameter increments that are exact discretizations of diffusion processes, shrinking like $\sqrt{\Delta t}$, so that the parameter distributions shrink as the depth grows (Assumption 3.1).
- Proves (Theorem 3.1, under Assumptions 3.1 and 3.2) that under regularity of the activations — the outer one vanishing at zero and three times continuously differentiable with its second and third derivatives of at most exponential tails growth, the inner one locally bounded and twice continuously differentiable — the continuous-time interpolation of the network converges in law to the solution of an explicit stochastic differential equation whose drift and diffusion are built from the first two derivatives of the activation at zero and the covariance of the parameter increments; Corollary 3.1 gives an equivalent form that keeps the driving sources, and Corollaries 3.2 and 3.3 specialize to matrix-normal and fully i.i.d. parameters with the $D^{-1/2}$ width scaling.
- Shows that the limit keeps the dependence on the input and does not collapse to perfectly correlated or constant functions, in contrast with i.i.d. initializations at the edge of chaos, whose deep feedforward networks lose their input dependence and concentrate on restrictive families (Section 1, Figure 1; Section 3.4).
- Reports numerically, for $\tanh$ and swish activations and $L = D = 500$, that the Euler discretization of the limiting stochastic differential equation matches the network at finite depth (Section 4.1), that the outputs of two inputs are far from perfectly correlated (Section 4.2, Figure 4), and that the distribution properties of the limit are similar across different orders of magnitude of $L$ and $D$, which the paper reads as suggesting a stochastic limit in the doubly infinite setting (Section 4.2, Figure 3; SM B.3), and that on MNIST the reparametrized gradients of the limiting parameterization train stably over all considered $L, D$ while standard gradients do not (Section 4.3, Figure 5).

## Limits

- The convergence is at initialization: the limiting object is the prior of the infinitely deep network, and the only training statement is an empirical one on MNIST with one epoch and a reparametrized gradient; the paper says that "results on forward propagation do not trivially translate to corresponding results on gradient back-propagation" (Section 5).
- The activations must be smooth (the outer activation three times continuously differentiable); ReLU is covered only through positive homogeneity, where the scaling of the parameter increments that is linear in the layer step makes the stochastic limit collapse to the deterministic ODE limit of Chen et al. (2018) (Section 3.4).
- The convergence rests on Theorem 2.1, which postulates that the weak solution of the limiting stochastic differential equation exists, is unique in law and non-explosive; without the non-explosiveness condition the limit can diverge to infinity with positive probability (Section 3.4, "Explosive solutions").
- The width is finite and fixed: the paper raises the doubly infinite limit $L, D \uparrow \infty$ as future work, noting that in that setting the order of the limits and the relative speed of $L$ and $D$ could affect the limiting dynamics (Section 5; Appendix C).
