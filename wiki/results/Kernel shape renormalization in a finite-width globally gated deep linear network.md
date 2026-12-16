---
type: result
summary: With one hidden layer in the finite-width thermodynamic limit, the posterior mean and variance of a globally gated deep linear network are given by a kernel renormalized by an M by M order parameter matrix U_1 that changes the kernel shape.
rigor: heuristic
provenance: published
source: "[[li2022globally]]"
locator: "Section 3, Eqs. (5) to (8); Appendix A.1"
assumes: ["[[Gated deep linear network (definition)]]", "[[Gaussian prior on the weights]]", "[[Gaussian likelihood with an inverse temperature]]", "[[Samples proportional to the hidden width]]"]
independent-of: ["data", "target", "algorithm"]
shows: []
quantity: ["[[Renormalized kernel of a globally gated deep linear network]]"]
uses: ["[[Renormalized kernel of a globally gated deep linear network]]"]
models: ["[[Gated deep linear network]]"]
architectures: []
review: draft
---

Take a [[Gated deep linear network (definition)|gated deep linear network]] of depth $2$, with one hidden layer of width $m$, input dimension $d$, $M$ gating units with gate vector $g(x)=(g_1(x),\dots,g_M(x))^\top$ and one scalar output. Let the parameters have a [[Gaussian prior on the weights|Gaussian prior]] of variance $\sigma_w^2$, and let the posterior be the one of the [[Gaussian likelihood with an inverse temperature|Gaussian likelihood]] with inverse temperature $\beta$, in the zero-temperature limit $\beta\to\infty$ that the source writes as the limit of vanishing temperature (Section 2, Eq. (2)). Let $n$ samples and $m$ go to infinity with $n/m$ converging to a finite positive constant, while $M$ stays fixed ([[Samples proportional to the hidden width]]).

Then the posterior mean predictor and its posterior variance at an input $x$ are

$$\langle f(x)\rangle = \tilde{\mathbf{k}}_1(x)^\top \tilde K_1^{-1} y, \qquad \operatorname{Var}(f(x)) = \tilde K_1(x,x) - \tilde{\mathbf{k}}_1(x)^\top \tilde K_1^{-1} \tilde{\mathbf{k}}_1(x),$$

where the variance is over the posterior and $\tilde K_1$ and $\tilde K_1(x,y)$ are the [[Renormalized kernel of a globally gated deep linear network|renormalized kernel]], $\tilde K_1$ is its $n\times n$ matrix on the training inputs, $\tilde{\mathbf{k}}_1(x)$ has entries $\tilde K_1(x,x_i)$, and $U_1$ is the $M\times M$ symmetric order parameter solving

$$U_1 = I_M - \frac{1}{mM} U_1^{1/2} G^\top \bigl[\tilde K_1^{-1}\circ K_0\bigr] G\, U_1^{1/2} + \frac{1}{mM} U_1^{1/2} G^\top \bigl[\tilde K_1^{-1} y y^\top \tilde K_1^{-1}\circ K_0\bigr] G\, U_1^{1/2},$$

with $G$ the $n\times M$ matrix of gate values on the training inputs, $K_0$ the $n\times n$ input kernel matrix with entries $\sigma_w^2 x_i^\top x_j/d$, and $\circ$ the element-wise product. When $M=1$ the renormalization multiplies the Gaussian-process kernel by a scalar; when $M>1$ the matrix $U_1$ changes both the amplitude and the shape of the kernel.

```quote
Comparing the matrix $\tilde{{\bf K}}_{1}$ to ${\bf K}_{GP}$, we
note that the GP kernel is renormalized by an an $M\times M$ matrix
order parameter ${\bf U}_{1}$. This order paramter satisfies the
self-consistent equation

$${\bf U}_{1}=I-\frac{1}{NM}{\bf U}_{1}^{1/2}{\bf g}^{\top}[\tilde{{\bf K}}_{1}^{-1}\circ{\bf K}_{0}]{\bf g}{\bf U}_{1}^{1/2}+\frac{1}{NM}{\bf U}_{1}^{1/2}{\bf g}^{\top}[\tilde{{\bf K}}_{1}^{-1}{\bf Y}{\bf Y}^{\top}\tilde{{\bf K}}_{1}^{-1}\circ{\bf K}_{0}]{\bf g}{\bf U}_{1}^{1/2}$$

(6)

where $\circ$ denotes element-wise multiplication. In the linear
case (which corresponds to $M=1)$, the GP kernel is renormalized
by a scalar factor. In the $M>1$ case, the effect of renormalization
is more drastic as it changes that not only the amplitude but also
the shape of the kernel. The renormalization matrix has an interesting
physical interpretation that relates it to the readout weights ${\bf a}$
of GGDLNs,

$$U_{1}^{mn}=\langle\frac{1}{N}\sum_{i=1}^{N}a_{m,i}a_{n,i}\rangle$$

(7)

The calculation can be extended to multiple layers with a new order
parameter introduced for each layer (see Appendix A). The predictor statistics for a input ${\bf x}$ can be expressed in
terms of the renormalized kernels, for a network with $L=1$

$$\langle f({\bf x})\rangle_{{\bf\Theta}}=\tilde{{\bf k}}_{1}({\bf x})^{\top}\tilde{{\bf K}}_{1}^{-1}{\bf Y},\langle\delta f({\bf x})^{2}\rangle_{{\bf\Theta}}=\tilde{K}_{1}({\bf x},{\bf x})-\tilde{{\bf k}}_{1}({\bf x})^{\top}\tilde{{\bf K}}_{1}^{-1}\tilde{{\bf k}}_{1}({\bf x})$$

(8)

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

## Derivation

The source derives the result in Section 3 and Appendix A.1 by integrating the readout weights $a$ out of the Gaussian posterior in the zero-temperature limit, leaving a partition function over the hidden weights whose kernel depends on them; in the limit $n,m\to\infty$ with $n/m$ fixed, the hidden weights are integrated out by introducing the auxiliary order parameter $U_1$ through a Fourier representation of a delta constraint, and a saddle-point equation gives Eq. (6). The remaining Gaussian integral over the auxiliary variables gives the predictor mean and variance of Eq. (8). The source presents this as exact in the thermodynamic limit, but it is a mean-field saddle-point derivation without a rigorous error bound, so it is recorded here as heuristic.

## Remarks

- The source writes the sample size as `P`, the hidden width as `N`, the prior standard deviation as `\sigma`, the training labels as `Y` and the gates on the training set as `g`; this note uses $n$, $m$, $\sigma_w$, $y$ and $G$.
- The source's Eq. (5) writes the Hamiltonian with a factor proportional to the hidden width and the normalization $1/\sigma_w^2$ in the prior; in the zero-temperature limit the posterior concentrates onto the solution space that yields zero training error, and the Gaussian prior biases that solution space towards weights with smaller $L_2$ norms.
- The derivation requires no distributional assumption on the inputs or the targets, and no assumption on the form of the gates beyond their being fixed functions of the input; the kernel depends on the data and targets through $G$, $K_0$, $y$ and $U_1$.
- The result is the posterior of the Bayesian model, which the source identifies with the equilibrium of Langevin dynamics with the MSE cost and Gaussian prior (Section 3 and Appendix B.2); it is not a statement about gradient descent, which the source compares numerically and qualitatively (Section 3 and Appendix C.5).
- The source extends the calculation to multiple hidden layers with one order parameter per layer in Appendix A.2, and gives the predictor statistics for a general depth in Eqs. (47) to (49) of Appendix A.3.
