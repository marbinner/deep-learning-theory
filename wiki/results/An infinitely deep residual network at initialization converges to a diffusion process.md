---
type: result
summary: An infinitely deep residual network with shrinking Gaussian parameter increments, at initialization, converges in law to a diffusion process whose drift and diffusion are built from the first two derivatives of the activation at zero.
rigor: proved
kind: theorem
provenance: published
source: "[[peluchetti2019infinitely]]"
locator: "Theorem 3.1, under Assumptions 3.1 and 3.2"
assumes: ["[[Euler-residual network]]", "[[Shrinking parameter increments of residual blocks]]", "[[Depth to infinity at a fixed terminal time]]"]
independent-of: [data, target, objective, algorithm]
uses: ["[[Residual connection]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Infinite-depth limits]]"]
review: draft
---

Let an [[Euler-residual network]] of fixed width $D$ have identity residual blocks with one activation $\varphi$ applied to the whole block,

$$h_{t+\Delta t} = h_t + \varphi\bigl(\Delta \Gamma_t \, \psi(h_t) + \Delta \beta_t\bigr), \qquad \Delta t = T/L,$$

whose parameters satisfy [[Shrinking parameter increments of residual blocks]], and let the activation $\varphi$ applied to the whole block vanish at zero and be three times continuously differentiable with its second and third derivatives of at most exponential growth, and let the activation $\psi$ applied inside the block be locally bounded and twice continuously differentiable. Then, as $L \to \infty$ at a fixed terminal time $T$, the continuous-time interpolation of the state of the network converges in law to the solution on $[0, T]$ of the stochastic differential equation

$$\mathrm{d}u_t = \varphi'(0)\,\bigl(\nu^b + \nu^W \psi(u_t)\bigr)\,\mathrm{d}t + \varphi'(0)\,\bigl(\operatorname{Var}[\varepsilon_t \psi(u_t) + \zeta_t \mid u_t]\bigr)^{1/2} \mathrm{d}\Xi_t + \frac{1}{2}\varphi''(0)\,\operatorname{diag}\bigl(\operatorname{Var}[\varepsilon_t \psi(u_t) + \zeta_t \mid u_t]\bigr) \mathrm{d}t,$$

with $u_0 = h_0$ and $\Xi_t$ a $D$-dimensional Brownian motion with independent components. The convergence rests on the source's Theorem 2.1, which postulates that the weak solution of the equation exists, is unique in law and non-explosive.

> [!notation]
> - $\psi$ — the activation applied inside the residual block, before the weights; $\varphi$ the activation applied to the whole block.
> - $u_t$ — the state of the diffusion limit at time $t$.
> - $\Xi_t$ — the $D$-dimensional Brownian motion that drives $\Gamma_t$ and, in the limit, the diffusion.
> - $D$ — the width of the state: every $h_t$ lies in $\mathbb{R}^D$.
> - $T$ — the terminal time of the flow, held fixed as the depth grows.
> - $\delta$ — the exponent of the moment condition of the diffusion-limit theorem: the increment has a finite moment of order $2 + \delta$.

```quote
#### Theorem 3.1 . Under Assumption 3.1 and Assumption 3.2 the continuous-time interpolation $\overline{\bm{x}}_{t}$ of $\bm{x}_{t}$ converges in law to the solution on $[0,T]$ of [...] with initial value $x_{0}=\bm{x}_{0}$ where $B_{t}$ is a $D$-dimensional BM vector with independent components.
```

## Proof

The source proves it in Appendix A of its Supplementary Material: a second-order Taylor expansion of $\varphi$ around zero of the block increment, the moment bounds of its Lemma A.1 on the derivatives of $\varphi$, and the diffusion-limit theorem it recalls as its Theorem 2.1 (from Nelson 1990), which turns the convergence of the conditional mean and variance of the increment at rate $\Delta t$, plus a moment condition of order $2 + \delta$, into convergence in law to the weak solution of the stochastic differential equation.

## Remarks

- The source writes the block with two activations, `$\phi$` outside and `$\psi$` inside, to cover shallow residual blocks in full generality; the statement above keeps both letters and names them. The source's `$\bm{x}_t$` is the state here, written $h_t$ in the network and $u_t$ in the limit; `$\Delta \Gamma_t$`, `$\Delta \beta_t$`, `$\nu^W$`, `$\nu^b$` are the same symbols as in [[Shrinking parameter increments of residual blocks]].
- Corollary 3.1 of the source gives an equivalent form of the limit that keeps the driving sources of stochasticity, $\mathrm{d}u_t^{(i)} = \varphi'(0)(\mathrm{d}\Gamma_t \psi(u_t^{(i)}) + \mathrm{d}\beta_t) + \frac{1}{2}\varphi''(0)(\mathrm{d}[\Gamma\psi(u^{(i)})]_t + \mathrm{d}[\beta]_t)$, and Corollaries 3.2 and 3.3 specialize the limit to matrix-normal and to fully i.i.d. parameters; under [[Fully independent shrinking parameter increments]] the limit is the equation of Corollary 3.3, with the $D^{-1/2}$ width scaling of the weights.
- The limit is a statement about the network at initialization: the parameters are random and nothing is trained. The source's only training statement is empirical, on MNIST with reparametrized gradients (Section 4.3), and it says that results on forward propagation do not trivially translate to back-propagation (Section 5).
- The width $D$ is finite and fixed; the source raises the doubly infinite limit $L, D \uparrow \infty$ as future work, in which the order of the limits and the relative speed of $L$ and $D$ could affect the limiting dynamics (Section 5; Appendix C).
- For a positively homogeneous activation such as ReLU, the scaling $\Delta \Gamma_t = \varepsilon_t \Delta t$ of the increments makes the stochastic limit collapse to the deterministic ordinary differential equation limit of [[chen2018neuronal]] (Section 3.4 of the source), which is why the two limits meet at ReLU.
