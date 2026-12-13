---
type: assumption
summary: The layers of a residual network each add a residual function of the state scaled by the inverse of the depth, so every layer is a perturbation of order one over the depth of the identity.
axis: architecture
source: "[[feng2026law]]"
locator: "Section 2.1, Eq. (1)"
review: draft
---

A network of $L$ layers with a state $z_\ell \in \mathbb{R}^{d_z}$ at layer $\ell$, a fixed linear input map $V$ and a residual block $F$ is an **inverse-depth residual network** when its layers follow the recursion

$$z_{0,L} = Vx, \qquad z_{\ell+1,L} = z_{\ell,L} + \frac{1}{L}\,F\bigl(z_{\ell,L}, \theta_\ell\bigr), \qquad \ell = 0, \dots, L-1,$$

with the state and parameter dimensions of every block fixed as $L$ grows, and the output is $z_{L,L}$. Every layer is one step of an explicit Euler scheme with step size $1/L$ for the flow of the field $F$, run over a depth interval of length one; the residual each layer adds is of order $L^{-1}$, so the network is a composition of $L$ near-identity maps. The block $F$ vanishes at the zero state, $F(0, \theta) = 0$.

```quote
At training time $t$, the depth-$L$ network is defined recursively by [...] Its output is $z_{L,L}(t;x)$. Consider the least-squares loss [...] The expectation is taken with respect to the data distribution $\rho$.
```

> [!notation]
> - $z_\ell$ — the state of the network at layer $\ell$: $z_{\ell,L}$ at depth $L$, in the source's notation; $z_{0,L}$ is the input and $z_{L,L}$ the output.
> - $F$ — the residual block: the function of the state and of the layer's parameters that every layer adds, scaled by $1/L$. The source writes it `\phi`, which this wiki renames because $\varphi$ is the activation function.
> - $V$ — the fixed linear map that carries the input into the state of the first layer.
> - $U$ — a trainable weight matrix, in the examples of admissible blocks; the other is the wiki's weight-matrix symbol $W$.

## Remarks

- The step size $1/L$ here is the inverse of the depth itself; in [[Euler-residual network]] the step is the terminal time divided by the depth, with a terminal time that may differ from one, and the parameters of the layer may also depend on the layer index. This condition fixes the terminal depth interval at one and takes the block to be the same function at every layer, with its own parameters.
- The scaling is what makes the layerwise gradient of the training loss of order $L^{-1}$, which is why the source pairs it with a gradient flow rescaled by $L$ ([[Rescaled gradient flow on the least-squares loss]]): without the rescaling the parameters make only an $O(L^{-1})$ displacement over an $O(1)$ training-time interval (Section 2.1 of the source).
- The source's examples of admissible blocks have globally bounded derivatives and bounded weight parameterizations, such as $\tanh(U)\tanh(\tanh(W)\tanh(z))$ with trainable matrices $U$ and $W$; a block of the form the source writes as `$U_{2}\sigma(U_{1}z)$`, with unconstrained trainable weight matrices, is excluded by the regularity conditions, not by the scaling (Assumptions 2.2 and 4.2; Section 5).