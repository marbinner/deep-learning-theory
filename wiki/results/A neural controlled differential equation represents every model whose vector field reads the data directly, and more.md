---
type: result
summary: Every model whose state follows an ODE with a vector field that reads the data path directly can be represented exactly by a neural controlled differential equation driven by that path, and not conversely.
rigor: proved
kind: theorem
provenance: published
source: "[[kidger2020neural]]"
locator: "Theorem C.1"
assumes: ["[[ODE network]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
about: ["[[Neural ODEs]]"]
review: draft
---

Let $v$ and $m$ be positive integers with $v + 1 < m$, and let $\widehat{q} : [\tau, T] \to \mathbb{R}^v$ be a continuous path of bounded variation, augmented with time to the data path $q_t = (\widehat{q}_t, t) \in \mathbb{R}^{v+1}$. Let the state of the first model follow, for a continuous vector field $h$ reading the state and the data path directly,

$$u^{h,\zeta,q}_{t} = u^{h,\zeta,q}_{\tau} + \int_{\tau}^{t} h(u^{h,\zeta,q}_{s}, q_s)\, \mathrm{d}s, \qquad u^{h,\zeta,q}_{\tau} = \rho(\zeta(q_\tau)),$$

with $\rho$ the orthogonal projection onto the first $m - v - 1$ coordinates and $\zeta$ a continuous map of the first observation to the hidden state; and let the state of the second model follow the controlled differential equation of the [[ODE network]] driven by the same path, for a continuous vector field $g$,

$$z^{g,\zeta,q}_{t} = z^{g,\zeta,q}_{\tau} + \int_{\tau}^{t} g(z^{g,\zeta,q}_{s})\, \mathrm{d}q_s, \qquad z^{g,\zeta,q}_{\tau} = \zeta(q_\tau).$$

Then the set of maps $\widehat{q} \mapsto \rho \circ z^{g,\zeta,q}$ strictly contains the set of maps $\widehat{q} \mapsto u^{h,\zeta,q}$: every equation of the first form may be represented exactly by an equation of the second, and there are equations of the second form that no equation of the first represents.

> [!notation]
> - $q_t$ — the data path: the continuous path of bounded variation $\widehat{q}$ augmented with time, $q_t = (\widehat{q}_t, t)$; the source writes it `X_t`.
> - $u_t$, $z_t$ — the states of the two models at time $t$: the data-driven ODE and the controlled differential equation; the source writes both `z_t`. ($u_t$ is the state here, not the state of the diffusion limit of [[An infinitely deep residual network at initialization converges to a diffusion process]], which this page does not use.)
> - $h$, $g$ — the vector fields of the two models: the field that reads the data directly and the driven field of the controlled differential equation; the source writes them `h_theta` and `f_theta`.
> - $\zeta$ — the continuous map of the first observation to the initial hidden state, as the source writes it.
> - $\rho$ — the orthogonal projection onto the first $m - v - 1$ coordinates; the source writes it `pi`.
> - $v$ — the number of channels of the data path without the time channel, as the source writes it.
> - $\tau$, $T$ — the initial and the terminal time of the solve, as the source writes them.
> - $s$ — the running time inside the integrals of the two equations; the source writes it `s`.

```quote
For any $\widehat{X}\in\mathbb{X}$, let $X_{t}=(\widehat{X}_{t},t)$. Let $\pi\colon\mathbb{R}^{w}\to\mathbb{R}^{w-v-1}$ be the orthogonal projection onto the first $w-v-1$ coordinates. [...] Similarly for any $h\in H$, any $\zeta\in\xi$, and any $\widehat{X}\in\mathbb{X}$, let $y^{f,X}\colon[\tau,T]\to\mathbb{R}^{w-v-1}$ be the unique solution to [...] with $y^{h,\zeta,X}_{\tau}=\pi(\zeta(X_{\tau}))$. Let $\mathcal{Y}=\left\{{\widehat{X}\mapsto y^{h,\zeta,X}}\,\left|\,{h\in H,\zeta\in\xi}\vphantom{{\widehat{X}\mapsto y^{h,\zeta,X}}}\right\}\right.$ and $\mathcal{Z}=\left\{{\widehat{X}\mapsto\pi\circ z^{f,\zeta,X}}\,\left|\,{f\in F,\zeta\in\xi}\vphantom{{\widehat{X}\mapsto\pi\circ z^{f,\zeta,X}}}\right\}\right.$. Then $\mathcal{Y}\subsetneq\mathcal{Z}$. In the above statement, then a practical choice of $f\in F$ or $h\in H$ will typically correspond to some trained neural network. [...] Any equation of the form $z_{t}=z_{0}+\int_{t_{0}}^{t}h_{\theta}(z_{s},X_{s})\mathrm{d}s$ may be represented exactly by a Neural CDE of the form $z_{t}=z_{0}+\int_{t_{0}}^{t}f_{\theta}(z_{s})\mathrm{d}X_{s}$. However the converse statement is not true. [...] The essential idea is that a Neural CDE can easily represent the identity function between paths, whilst the alternative cannot.
```

## Proof

The source proves it in its Appendix C, Theorem C.1. The containment: given $h$, the driven model with the field that carries the state along the data path in its last $v+1$ channels and applies $h$ to the rest reproduces $u^{h,\zeta,q}$ exactly, by uniqueness of the solution of the ordinary differential equation. The strictness: a constant driven field makes the first channel of the state follow the data path itself, $\frac{\mathrm{d}q^1}{\mathrm{d}t}$ at time $t$, which no field $h$ of the state, the time and the value at the initial time alone can produce for every differentiable path.

## Remarks

- The source writes the driven model with the field $f_\theta$ a neural network and the alternative with $h_\theta$ "directly applied to and potentially nonlinear in $X_s$" (Section 3.3); the theorem itself is about continuous fields and continuous paths, and the neural networks are the practical case.
- The statement is a statement about what the two model classes can represent, for every path: the driven class is strictly larger because the controlled differential equation reads the whole path through its driver, while the data-driven ODE reads the path only pointwise in time.
- The source speculates that this is the reason its neural controlled differential equation substantially outperforms the GRU-ODE, an alternative ODE model of the data-driven form, in its experiments (Section 3.3); the experiments themselves are in [[kidger2020neural]].
- The theorem needs $m > v + 1$ because the driven model records the data path into $v+1$ of its hidden channels to read it nonlinearly; the strictness half does not need that condition (Appendix C, after Theorem C.1).