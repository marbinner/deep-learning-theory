---
type: definition
kind: object
summary: A flow whose transformation is the solution of an ordinary differential equation with a velocity field that is uniformly Lipschitz in the state and continuous in time.
axis: architecture
source: "[[papamakarios2021normalizing]]"
locator: "Section 4.1, Eqs. (75)–(77)"
uses: ["[[Normalizing flow]]"]
review: draft
---

A **continuous-time flow** is a flow whose transformation is obtained by integrating an ordinary differential equation on $\mathbb{R}^d$ rather than by composing a finite number of maps:

$$\frac{\mathrm{d} \zeta_\tau}{\mathrm{d}\tau} = v(\zeta_\tau, \tau), \qquad \tau \in [\tau_0, \tau_1], \qquad \zeta_{\tau_0} = z,$$

where $v$ is the velocity field, uniformly Lipschitz in the state with a constant that does not depend on the time, and continuous in the time. Under those conditions Picard's theorem gives a unique solution through every initial state, so the map $T$ that sends $z$ to $\zeta_{\tau_1}$ is defined and invertible; the inverse is the same equation integrated backwards from $\tau_1$ to $\tau_0$, which costs the same as the forward integration. The definition therefore needs no condition on the structure of $v$ beyond the Lipschitz condition, unlike the discrete constructions whose layers must be designed to be invertible with a cheap Jacobian determinant. The transformation of the flow is the map $T$ from the initial state to the state at the final time, and its velocity field is $v$.

> [!notation]
> - $\tau$ — the time of a continuous-time flow, from $\tau_0$ to $\tau_1$; the source writes it `t`.
> - $\tau_0$ — the initial time, at which the state is the base variable $z$.
> - $\tau_1$ — the final time, at which the state is the observed point $x$.
> - $v$ — the velocity field: the time derivative of the state, a function of the state and the time.
> - $\zeta_\tau$ — the state of the continuous-time flow at time $\tau$: the base variable $z$ carried along the flow, so that $\zeta_{\tau_0} = z$.

```quote
Let ${\mathbf{z}}_{t}$ denote the flow’s state at time $t$ (or ‘step’ $t$, thinking in the discrete setting). Time $t$ is assumed to run continuously from $t_{0}$ to $t_{1}$, such that ${\mathbf{z}}_{t_{0}}={\mathbf{u}}$ and ${\mathbf{z}}_{t_{1}}={\mathbf{x}}$. A continuous-time flow is constructed by parameterizing the time derivative of ${\mathbf{z}}_{t}$ with a function $g_{\bm{\phi}}$ with parameters ${\bm{\phi}}$, yielding the following ordinary differential equation (ODE):

$$\frac{d{\mathbf{z}}_{t}}{dt}=g_{{\bm{\phi}}}(t,{\mathbf{z}}_{t}).$$

(75)

The function $g_{{\bm{\phi}}}$ takes as inputs both the time $t$ and the flow’s state ${\mathbf{z}}_{t}$, and outputs the time derivative of ${\mathbf{z}}_{t}$ at time $t$. The only requirements for $g_{{\bm{\phi}}}$ are that it be uniformly Lipschitz continuous in ${\mathbf{z}}_{t}$ (meaning that there is a single Lipschitz constant that works for all $t$) and continuous in $t$ (Chen et al., 2018).
```

## Remarks

- The source writes the velocity field as `g_phi`, the time as `t`, the times as `t_0` and `t_1`, the state as `z_t` and the base variable as `u`; this note writes them $v$, $\tau$, $\tau_0$, $\tau_1$, $z_\tau$ and $z$, because $t$ is the training time of the wiki and $z$ the base variable of a flow.
- The survey also states the inverse transformation as an integral of the velocity field backwards, and observes that switching the limits of the integral is the same as negating it (Section 4.1, Eq. (77)).
- A continuous-time flow is a flow in the sense of the definition of a normalizing flow: its transformation is a diffeomorphism, and its density follows from the change of variables. The change of the log-density along the flow is the subject of the instantaneous change of variables.