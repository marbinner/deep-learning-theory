---
type: result
summary: The limiting diffusion of an infinitely deep residual network keeps its dependence on the input — a consequence of the source's convergence theorem — and its outputs of two inputs are not perfectly correlated.
rigor: proved
provenance: published
source: "[[peluchetti2019infinitely]]"
locator: "Section 3.4, from Theorem 3.1 and Corollary 3.3"
assumes: ["[[Euler-residual network]]", "[[Fully independent shrinking parameter increments]]", "[[Depth to infinity at a fixed terminal time]]"]
independent-of: [data, target, objective, algorithm]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Infinite-depth limits]]"]
review: draft
---

For the residual network of [[An infinitely deep residual network at initialization converges to a diffusion process]] with fully i.i.d. shrinking parameter increments, the limit keeps the dependence on the input: a consequence of Theorem 3.1 of the source is that the distribution of the output given the input converges to the transition density of the limiting diffusion at the finite terminal time $T$, and since $T$ is finite the dependence on the input does not vanish as the depth grows. The joint evolution of the states of two inputs is not perfectly correlated unless there are no weight parameters, a consequence the source draws of the limiting equations in the parameterizations of its Assumptions 3.3 and 3.4, and the bracket of Corollary 3.3 is positive whenever the weights have noise. The source checks both numerically: for $\tanh$ and swish activations at $L = D = 500$, the correlation between the outputs of two inputs stays far from $1$ (Section 4.2, Figure 4), while a feedforward network with i.i.d. parameters at the edge of chaos shows outputs of any two inputs perfectly correlated and almost constant function samples.

```quote
Non-vanishing input dependency: a consequence of Theorem 3.1 is that the distribution of the ResNet output given the input $p(\bm{x}_{T}|\bm{x}_{0})$ converges to the transition density $p(x_{T}|x_{0})$ of the solution of Equation 12. As $T$ is finite, the dependency on the input does not vanish in the limit of infinite total depth $L$ and can be controlled via the parameter distributions and $T$. [...] Flexible output distributions: from Equation 12-Equation 13 we see that the joint evolution of $x_{t}^{(i)},x_{t}^{(j)}$ corresponding to $x_{0}^{(i)},x_{0}^{(j)}$ is not perfectly correlated (unless there are no weight parameters, a not very relevant case). This remains true also in the parameterizations of Assumption 3.3 and Assumption 3.4.
```

> [!notation]
> - $T$ — the terminal time of the flow, held fixed as the depth grows.
> - $D$ — the width of the state: every $h_t$ lies in $\mathbb{R}^D$.

## Proof

The source states both halves as consequences of its own theorem, in Section 3.4. The first: the distribution of the ResNet output given the input converges to the transition density of the limiting diffusion (Equation 12), and since the terminal time $T$ is finite, the dependence on the input does not vanish in the limit of infinite depth. The second: from the limiting equations the joint evolution of the two states is not perfectly correlated unless there are no weight parameters, and this holds also in the parameterizations of the source's Assumptions 3.3 and 3.4; under [[Fully independent shrinking parameter increments]] the bracket of Corollary 3.3, $d[x^{(i)},x^{(j)}]_{t}=\varphi'(0)^{2}\bigl(\sigma_b^{2} + \frac{\sigma_w^{2}}{D}\langle \psi(u_t^{(i)}), \psi(u_t^{(j)}) \rangle\bigr)\,\mathrm{d}t$ times the identity matrix, carries the inner product of the two activations, which the source reads as making the joint evolution not perfectly correlated (its Section 3.4).

## Numerical check

The experiments are those of Sections 4.1 and 4.2 of the source. The model is the identity residual network of [[Fully independent shrinking parameter increments]] with the block activation $\varphi = \tanh$ (and swish, $\varphi(u) = u/(\mathrm{e}^{u} + 1)$), $\sigma_w^2 = \sigma_b^2 = 1$, $T = 1$, the input copied across all $D$ dimensions, and $L = D = 500$; the sanity check simulates $10{,}000$ draws of the first dimension of the state from the network recursion and from the Euler discretization of the limiting stochastic differential equation and compares their distributions (Figure 2). The function-space experiment draws $10{,}000$ functions over $400$ equally spaced inputs on $[-2, 2]$ from the network recursion at several combinations of $L$ and $D$ (Figure 3), and, at $L = D = 500$, compares the output correlations of two inputs with those of a feedforward network at the edge of chaos with $\tanh$ and ReLU activations and $500$ layers of $500$ units (Figure 1 of the source, Figure 4 here): for different inputs the output correlations are far from $1$ (Section 4.2). The experiments are at initialization: no training is run in them.

## Remarks

- The first half of the finding is a proved consequence of the source's convergence theorem; the second half is a numerical check at one finite setting, $L = D = 500$, that the network is close to the limit. Neither is a theorem about every deep network, and the source is explicit that the comparison networks at the edge of chaos are feedforward, with the residual networks suffering similar issues plus an unbounded variance of the pre-activations (Section 1).
- The swish case has $\varphi'(0) = \varphi''(0) = 1/2$ and does not satisfy the non-explosiveness condition of the theorem, yet no divergent trajectory was observed in $10{,}000$ draws (Section 4.2).
- The source reports similar distribution properties across different orders of magnitude of $D$, which it reads as suggesting the existence of a stochastic limit in the doubly infinite setting where $L$ and $D$ both go to infinity (Section 4.2); no theorem covers that setting.
