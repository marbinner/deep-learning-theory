---
type: assumption
summary: The number of layers goes to infinity while the terminal time of the flow is held fixed, so that the step size of the scheme goes to zero.
axis: regime
source: "[[peluchetti2019infinitely]]"
locator: "Section 2"
review: draft
---

The network has $L$ layers whose states live on a time interval $[0, T]$ of fixed terminal time $T$, with the layer step $\Delta t = T/L$. The limit is taken as $L \to \infty$, so that $\Delta t \downarrow 0$ and the step of the numerical scheme vanishes, while $T$ stays fixed: the state of the network is compared with the solution of the differential equation on the whole interval $[0, T]$, not on an interval that grows with the depth.

> [!notation]
> - $h$ — the state of the network or of its flow: $h_t$ at layer $t$, $h(t)$ at time $t$, with $h_0$ and $h(0)$ the input and $h_L$ and $h(T)$ the output; $h'$ a second state.
> - $T$ — the terminal time of the flow, held fixed as the depth grows.
> - $\Delta t$ — the step size of the Euler scheme, the terminal time divided by the number of layers.
> - $D$ — the width of the state: every $h_t$ lies in $\mathbb{R}^D$.

```quote
Our strategy to enforce desirable properties on $p(\bm{x}_{T}|\bm{x}_{0})$ consists in having a NN converge, as the number of layers $L$ go to infinity ($\Delta t\downarrow 0$), to a continuous-time stochastic process on the time interval $[0,T]$. [...] The convergence established in Theorem 2.1 is strong in the sense that it concerns the convergence of the distribution of the stochastic process $(\overline{\bm{x}}_{t})_{t\in[0,T]}$ as a stochastic object on the whole time interval $[0,T]$ to the diffusion limit $(x_{t})_{t\in[0,T]}$ as $L\uparrow\infty$.
```

## Remarks

- The terminal time is held fixed throughout; what happens when it grows with the depth is a different question that neither [[chen2018neuronal]] nor [[peluchetti2019infinitely]] addresses, and the source raises the doubly infinite limit in which the depth and the width both grow as future work (Section 5; Appendix C).
- [[chen2018neuronal]] take the same limit of their layers — the recursion as the step shrinks at a fixed terminal time — and read it as the definition of their model rather than as a theorem; this condition is the regime both limits of [[Infinite-depth limits]] are taken in.
- The condition is about which size is large and at what it is held: the depth goes to infinity, the terminal time and the width do not. It does not say how the width behaves; the diffusion limit of [[An infinitely deep residual network at initialization converges to a diffusion process]] holds at a finite fixed width $D$.
