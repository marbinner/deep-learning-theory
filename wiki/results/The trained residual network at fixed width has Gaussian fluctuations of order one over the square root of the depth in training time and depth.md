---
type: result
summary: The fluctuations of a trained fixed-width inverse-depth residual network, scaled by the square root of the depth, converge jointly in training time and depth to a centered Gaussian field solving a coupled linear system.
rigor: proved
kind: theorem
provenance: published
source: "[[feng2026law]]"
locator: "Theorem 4.5"
assumes: ["[[Inverse-depth scaling of residual blocks]]", "[[Smooth residual block with bounded third derivatives]]", "[[Depth-dependent independent layer initialization from a path law]]", "[[Rescaled gradient flow on the least-squares loss]]", "[[Depth tending to infinity at a fixed width]]", "[[Data distribution with bounded support]]"]
independent-of: [target, objective]
uses: ["[[Gradient flow (definition)]]", "[[Squared loss]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Infinite-depth limits]]"]
review: draft
---

Take an [[Inverse-depth scaling of residual blocks|inverse-depth residual network]] of depth $L$ with a residual block $F$ that is [[Smooth residual block with bounded third derivatives|three times continuously differentiable with bounded third derivatives]], whose layer parameters are [[Depth-dependent independent layer initialization from a path law|initialized independently across layers from the marginals of a path law]], and train it by the [[Rescaled gradient flow on the least-squares loss|rescaled gradient flow]] of the population [[Squared loss|squared loss]]. Let $\mathcal{Z}_t$ be the continuum forward state of the source's continuum training dynamics and let $G$ be the limiting forward fluctuation field, the source's $G$: a centered Gaussian field of the training time $t$ and the normalized depth $s$, the solution of the source's coupled linear forward–adjoint–parameter system driven by a Gaussian field whose covariance is set by the initialization laws and the continuum dynamics. Then, as the depth $L$ tends to infinity at a fixed width ([[Depth tending to infinity at a fixed width]]) on a fixed training-time interval $[0, T]$, the $\sqrt{L}$-scaled forward fluctuation of the output converges in law,

$$\sqrt{L}\Bigl[z_{L,L}(t;\cdot)-\mathcal{Z}_{t}(1;\cdot)\Bigr]\Longrightarrow G(t,1;\cdot)\quad\text{ in }C\bigl([0,T];L^{2}(\rho_{X})\bigr),$$

jointly with the adjoint fluctuation, and the triple of forward, adjoint and parameter fluctuations is jointly centered Gaussian. The leading-order variability of the trained network around its continuum limit is therefore of order $L^{-1/2}$ and is Gaussian, accumulated along the depth and coupled across training time by the forward and adjoint equations.

```quote
Suppose that Assumptions 2.3 and 4.2 hold. Let $W=(W^{Z},W^{P})$ be the Gaussian field defined by (42) and $(G,H,Q)=\mathcal{S}(W)$ be the unique solution of (48). Then [...] Moreover, $(G,H,Q)$ is jointly centered Gaussian.
```

> [!notation]
> - $z_{L,L}$ — the output state of the depth-$L$ network, in the source's notation.
> - $\mathcal{Z}_t$ — the continuum forward state at training time $t$ and normalized depth $s$. The source writes it `Z_t`.
> - $G$ — the limiting forward fluctuation field: a centered Gaussian field of the training time $t$ and the normalized depth $s$; $G(t,1;\cdot)$ its value at the output. The source writes it `G`.
> - $\rho_X$ — the distribution of the inputs under the data distribution; the source's $d_z$ is the fixed state dimension of one residual block, which this note leaves out of the formula.

## Proof

The source proves it in Section 4.3 (Theorem 4.5). It first shows that the sampling field of the independent initialization converges to a Gaussian field (its Proposition 4.1), that the linear forward–adjoint–parameter system driven by that field has a unique continuous solution map (its Proposition 4.3), and that the exact trained fluctuations agree with the linear response driven by the same field in probability (its Lemma 4.4, an asymptotic linearization); the continuous mapping theorem and Slutsky's theorem then transfer the Gaussian limit of the sampling field to the trained fluctuations.

## Remarks

- The fluctuation scale $L^{-1/2}$ is the one the [[A trained residual network at fixed width converges to its continuum training dynamics with mean-square error of order one over the depth|law of large numbers]] leaves open: that theorem bounds the mean-square error by $C_T/L$, and this theorem says the $\sqrt{L}$-scaled error has a Gaussian limit.
- The limit is a field in both the training time and the depth, not a single Gaussian variable: the fluctuations at different depths and times are correlated through the coupled system, and the parameter fluctuations are coupled across layers even though the initialization is independent (Section 4 of the source).
- The extra hypothesis over the law of large numbers is the third-order smoothness of [[Smooth residual block with bounded third derivatives]]; the law of large numbers needs only the second-order bounds of [[Smooth residual block with bounded derivatives]].
- Two consequences the source draws are a central limit theorem for the training loss (its Corollary 4.6, possibly degenerate) and the prediction variability of two independently initialized networks (its Corollary 4.8: the $\sqrt{L}$-scaled difference of their outputs converges to $\sqrt{2}$ times $G$, so $L$ times the mean-square discrepancy of their outputs converges to twice the trace of the covariance of $G(t,1)$).