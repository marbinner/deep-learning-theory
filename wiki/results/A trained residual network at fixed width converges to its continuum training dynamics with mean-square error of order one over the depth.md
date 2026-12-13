---
type: result
summary: A trained fixed-width inverse-depth residual network under depth-rescaled gradient flow has forward states converging in mean square to its continuum training dynamics, with error of order one over the depth.
rigor: proved
kind: theorem
provenance: published
source: "[[feng2026law]]"
locator: "Theorem 3.4"
assumes: ["[[Inverse-depth scaling of residual blocks]]", "[[Smooth residual block with bounded derivatives]]", "[[Depth-dependent independent layer initialization from a path law]]", "[[Rescaled gradient flow on the least-squares loss]]", "[[Depth tending to infinity at a fixed width]]", "[[Data distribution with bounded support]]"]
independent-of: [target, objective]
uses: ["[[Gradient flow (definition)]]", "[[Squared loss]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Infinite-depth limits]]"]
review: draft
---

Take an [[Inverse-depth scaling of residual blocks|inverse-depth residual network]] of depth $L$ with a residual block $F$ that is [[Smooth residual block with bounded derivatives|twice continuously differentiable with bounded first and second derivatives and vanishing at the zero state]], whose layer parameters are [[Depth-dependent independent layer initialization from a path law|initialized independently across layers from the marginals of a path law]], and train it by the [[Rescaled gradient flow on the least-squares loss|rescaled gradient flow]] of the population [[Squared loss|squared loss]]. Let the continuum training dynamics of [[feng2026law]] be the self-consistent path law $\mu(t)$ of the source's Proposition 2.5, with continuum forward state $\mathcal{Z}_t(s;x)$ at normalized depth $s$ and training time $t$. Then, as the depth $L$ tends to infinity at a fixed width ([[Depth tending to infinity at a fixed width]]) and on any fixed training-time interval $[0, T]$, there is a constant $C_T$, independent of $L$, such that the trained forward state $z_{\ell,L}(t;x)$ at every layer $\ell$ satisfies

$$\sup_{t\in[0,T]}\max_{0\leq\ell\leq L}\sup_{x\in\operatorname{supp}\rho_X}\mathbb{E}\left|z_{\ell,L}(t;x)-\mathcal{Z}_{t}(s_{\ell};x)\right|^{2}\leq\frac{C_T}{L},$$

and in particular at the output layer,

$$\sup_{t\in[0,T]}\sup_{x\in\operatorname{supp}\rho_X}\mathbb{E}\left|z_{L,L}(t;x)-\mathcal{Z}_{t}(1;x)\right|^{2}\leq\frac{C_T}{L}$$

The mean-square error of the trained network and of its continuum limit is therefore of order $L^{-1}$, uniformly over layers, over the inputs of the data support and over the whole training-time interval. The same bound holds for the trained adjoints and, averaged over layers, for the trained layer parameters against the continuum characteristics that start from the same initial values (the source's Proposition 3.3).

> [!notation]
> - $z_{\ell,L}$ — the state of the depth-$L$ network at layer $\ell$, in the source's notation; $z_{L,L}$ its output.
> - $\mathcal{Z}_t$ — the continuum forward state at training time $t$ and normalized depth $s$, the solution of the source's continuum dynamics; $\mathcal{Z}_t(s;x)$ its value on the input $x$. The source writes it `Z_t`.
> - $s_\ell$ — the normalized depth of layer $\ell$: $\ell/L$.
> - $C_T$ — the constant of the mean-square bound, depending on the training-time interval $T$ and on the regularity and data bounds but not on the depth $L$.
> - $T$ — the length of the training-time interval $[0, T]$ on which the result holds.
> - $\operatorname{supp}$ — the support of a distribution; $\rho_X$ the distribution of the inputs under the data distribution, and $\operatorname{supp}\rho_X$ its support.

```quote
Under Assumptions 2.2 and 2.3, there exists $C_{T}<\infty$, independent of $L$, such that [...]
```

## Proof

The source proves it in Section 3.5 (Theorem 3.4), by combining the auxiliary forward law of large numbers of its Lemma 3.1 — the independent continuum characteristics driven by the same path law converge to the continuum forward state at rate $L^{-1}$ — with the parameter-coupling estimate of its Proposition 3.3, which bounds the mean-square discrepancy between the trained layer parameters and their independent auxiliary counterparts by $C_T/L$ through a Gronwall argument in training time; the triangle inequality then gives the bound for the trained state.

## Remarks

- The bound is on the mean-square error and is uniform in the training time only over a fixed finite interval $[0, T]$; the source states nothing about the behaviour as $T$ grows with the depth (Section 5).
- Training couples the layer parameters through the forward and adjoint states even though they are independent at initialization; the result says that this coupling does not destroy the depth-induced averaging, and the mean-square error stays at order $L^{-1}$ (Section 1.2 of the source).
- The companion central limit theorem ([[The trained residual network at fixed width has Gaussian fluctuations of order one over the square root of the depth in training time and depth]]) identifies the next order: the $\sqrt{L}$-scaled error that this theorem bounds is asymptotically Gaussian.
- The result needs only the second-order bounds of [[Smooth residual block with bounded derivatives]]; the third-order bounds of [[Smooth residual block with bounded third derivatives]] are needed only for the central limit theorem.