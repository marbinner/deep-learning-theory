---
type: definition
kind: quantity
summary: The kernel of a globally gated deep linear network at finite width, obtained by inserting a data-dependent order parameter matrix between the gating vectors of the Gaussian-process kernel.
source: "[[li2022globally]]"
locator: "Section 3, Eqs. (5), (6) and (8)"
review: draft
---

Let a [[Gated deep linear network (definition)|gated deep linear network]] have one hidden layer (depth $2$), hidden width $m$, input dimension $d$, $M$ gating units with gate vector $g(x) = (g_1(x),\dots,g_M(x))^\top$, and Gaussian prior variance $\sigma_w^2$. Let the $M\times M$ symmetric order parameter matrix $U_1$ be a solution of the self-consistent equation

$$U_1 = I_M - \frac{1}{mM} U_1^{1/2} G^\top \bigl[\tilde K_1^{-1}\circ K_0\bigr] G\, U_1^{1/2} + \frac{1}{mM} U_1^{1/2} G^\top \bigl[\tilde K_1^{-1} y y^\top \tilde K_1^{-1}\circ K_0\bigr] G\, U_1^{1/2},$$

where $G$ is the $n\times M$ matrix whose rows are $g(x_i)^\top$, $K_0$ is the $n\times n$ matrix with entries $K_0(x_i,x_j)=\sigma_w^2 x_i^\top x_j/d$, $y$ is the vector of training labels, $\circ$ is the element-wise product, and $\tilde K_1$ is the $n\times n$ matrix with entries $\tilde K_1(x_i,x_j)$ below. The **renormalized kernel** of the network is the function

$$\tilde K_1(x,x') = \left(\frac{1}{M} g(x)^\top U_1 g(x')\right) K_0(x,x'), \qquad K_0(x,x')=\frac{\sigma_w^2}{d} x^\top x'.$$

It replaces the Gaussian-process kernel $K_{\mathrm{GP}}(x,x') = \bigl(\sigma_w^2 g(x)^\top g(x')/M\bigr)K_0(x,x')$ of the infinite-width limit by inserting the matrix $U_1$ between the gate vectors; the source calls this kernel shape renormalization.

```quote
where $\tilde{K}_{1}({\bf x},{\bf y})=(\frac{1}{M}{\bf g}({\bf x})^{\top}{\bf U}_{1}{\bf g}({\bf y}))K_{0}({\bf x},{\bf y})$
denotes the renormalized kernel function for two arbitrary inputs ${\bf x}$
and ${\bf y}$, $\tilde{{\bf K}}_{1}$ denotes the $P\times P$ renormalized
kernel matrix on the training data, and $\tilde{{\bf k}}_{1}({\bf x})$ is
a $P$-dimensional vector, $\tilde{k}_{1}^{\mu}({\bf x})=K({\bf x},{\bf x}^{\mu})$.
```

> [!notation]
> - $U_1$ — the $M\times M$ symmetric order parameter matrix of a one-hidden-layer network.
> - $G$ — the $n\times M$ matrix of gate values on the training inputs, with rows $g(x_i)^\top$.
> - $\tilde K_1$ — the renormalized kernel of a one-hidden-layer network: $\tilde K_1(x,x')$ on two inputs, and its matrix of values on the training inputs.
> - $\tilde{\mathbf{k}}_1$ — the vector of renormalized kernel values between a test input and the training inputs.
> - $K_0$ — the input kernel, $K_0(x,x')=\sigma_w^2 x^\top x'/d$.
> - $M$ — the number of gating units of the network.

## Remarks

- The source also extends the construction to a network with $L-1$ hidden layers, which is wiki depth $L$: there is one order parameter matrix per hidden layer, of size $M^l\times M^l$ for layer $l=1,\dots,L-1$, and the renormalized kernel is obtained by applying the recursion of Eqs. (40) to (42) of Appendix A.2 and Eq. (47) of Appendix A.3, giving $\tilde K_{L-1}$ for a network of depth $L$ (the source's $\tilde K_L$ for a network with $L$ hidden layers).
- For $M=1$, the linear case, $U_1$ is a scalar and renormalization changes only the amplitude of the kernel; for $M>1$ it changes the shape as well (Section 3).
