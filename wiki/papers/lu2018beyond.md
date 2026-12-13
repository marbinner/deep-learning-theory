---
type: paper
title: "Beyond Finite Layer Neural Networks: Bridging Deep Architectures and Numerical Differential Equations"
authors: [Yiping Lu, Aoxiao Zhong, Quanzheng Li, Bin Dong]
year: 2018
venue: "International Conference on Machine Learning, PMLR 80"
arxiv: "1710.10121"
summary: Reads residual-style architectures as numerical discretizations of ordinary differential equations, and designs a new architecture from a linear multi-step scheme, with an explanation of its gain through modified equations.
review: draft
---

> [!notation]
> - $u_n$ — the state of the network at block $n$, as the source writes it.
> - $\dot{u}$, $\ddot{u}$ — the first and second derivatives of $u$ with respect to the continuous time of the scheme's modified equation.
> - $\Delta$ — the layer step of the scheme, as the source writes it.

## What it shows

- Shows that the residual block of ResNet, $u_{n+1} = u_n + \Delta t\, f(u_n)$, is one step of the forward Euler discretization of the ODE $u_t = f(u)$, and that PolyNet approximates the backward Euler scheme, FractalNet a second-order Runge-Kutta scheme, and RevNet a forward Euler scheme for a coupled system (Section 2.1, Table 1).
- Reads ResNet as a discretization from two directions at once: each residual block is one step of a discrete dynamic system whose continuum limit is an ODE, so dropping residual blocks after training amounts to changing the step size of the dynamic system while dropping a sub-sampling layer breaks the ODE model (Section 1.1).
- Proposes the LM-architecture, $u_{n+1} = (1 - k_n) u_n + k_n u_{n-1} + f(u_n)$ with trainable scalars $k_n$, as a two-step linear multi-step approximation of the same ODE (Section 2.2, Eq. (1)), applicable to any ResNet-like network.
- Explains the accuracy gain of the LM-architecture through the modified equation of its scheme, $$(1 + k_n)\dot{u}_n + (1 - k_n)\frac{\Delta t}{2}\ddot{u}_n = f(u_n)$$, whose second-order term is larger than that of forward Euler when $k_n \le 0$, an acceleration term when $f$ is a gradient and a dispersive one when $f$ is an elliptic operator (Section 2.2, Eqs. (2) and (3)).
- Reports on CIFAR-10 and CIFAR-100 and ImageNet that LM-ResNet and LM-ResNeXt reach lower test error than ResNet and ResNeXt at comparable parameter counts, and compress the original networks by more than 50% at similar performance (Tables 2 and 3; the 56-layer LM-ResNet matches the 110-layer ResNet on CIFAR-10, the 164-layer LM-ResNet the 1001-layer ResNet on CIFAR-100).
- Interprets noise injection during training — [[Shake-Shake regularization]] and [[Stochastic depth]] — as weak approximation of stochastic dynamic systems under the moment condition (5) of its Appendix B, for stochastic depth under the further assumption that one minus twice the survival probability of a block is of the order of the square root of the layer step; casts stochastic training as a stochastic control problem; and extends stochastic depth to the LM-architecture, reaching 4.80% test error on CIFAR-10 with LM-ResNet110 (Section 3, Table 4).
## Limits

- The correspondence between an architecture and a numerical scheme is an interpretation that guides design; the accuracy claims are empirical comparisons on CIFAR and ImageNet, not theorems, and the explanation of the gain is through the formal modified equation of the scheme, whose stability condition $-1 \le k_n \le 1$ the authors observe their trained parameters mostly satisfy rather than prove.
- The continuum limit is taken only as a design viewpoint: the paper says that if ODEs are regarded as the continuum limits of neural networks with infinite layers "more tools from mathematical analysis can be used in the study of neural networks" as future work (Section 4), and no convergence theorem for a limit of infinite depth is proved.
- The weak-approximation results for stochastic training rest on the conditions of Appendix B (moment conditions on the injected noise, $(1 - 2p_n) = O(\sqrt{\Delta t})$ for stochastic depth); the paper does not prove that a trained network's accuracy follows from the stochastic control formulation.