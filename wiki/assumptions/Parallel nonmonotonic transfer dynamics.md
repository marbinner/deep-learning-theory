---
type: assumption
summary: The network evolves in parallel discrete time through a damped local potential and a nonmonotonic transfer function, with a binary readout given by the sign of the potential.
axis: algorithm
models: ["[[Hopfield network]]"]
source: "[[callegaris2026dmft]]"
locator: "Section II, Eqs. (4) to (6)"
review: draft
---

The network evolves by **parallel dynamics with a nonmonotonic transfer function**. At discrete time $\tau$, neuron $i$ has a local potential $a_i(\tau)$, a transfer output $\chi_i(\tau)$, and a binary state $\varepsilon_i(\tau)$ given by

$$a_i(\tau+1) = a_i(\tau) + \gamma\left[-a_i(\tau) + \sum_{j \ne i} J_{ij} \chi_j(\tau)\right], \qquad \chi_i(\tau) = \psi\bigl(a_i(\tau)\bigr), \qquad \varepsilon_i(\tau) = \operatorname{sign}\bigl(a_i(\tau)\bigr),$$

for $\tau \ge 1$, from $a_i(0) = 0$ and a prescribed binary initial state $\varepsilon_i(0) = \chi_i(0) = \varepsilon_i^0$. Here $\gamma > 0$ is the time step, $J_{ij}$ are the symmetric Hebbian couplings, and $\psi$ is the source's nonmonotonic transfer function, which increases near zero and decreases when $|a_i|$ is larger.

> [!notation]
> - $N$ — the number of neurons of the network.
> - $\tau$ — the discrete time step of the dynamics.
> - $a_i(\tau)$ — the local potential of neuron $i$ at time $\tau$.
> - $\chi_i(\tau)$ — the continuous transfer output of neuron $i$ at time $\tau$.
> - $\varepsilon_i(\tau)$ — the binary state of neuron $i$ of the network at time $\tau$; $\varepsilon_i^0 = \varepsilon_i(0)$ is the prescribed initial binary state.
> - $\gamma$ — the time step of the parallel dynamics.
> - $J_{ij}$ — the Hebbian coupling from neuron $j$ to neuron $i$.
> - $\psi$ — the nonmonotonic transfer function of the source, which increases near zero and decreases when $|a_i|$ is larger.
> - $\operatorname{sign}$ — the sign function: $+1$ on a non-negative argument and $-1$ on a negative one; the source uses `sign` and sets $\operatorname{sign}(0)=+1$.

```quote
Let $a_{i}(t)$ be the local
potential, $x_{i}(t)$ the transfer function output, $\gamma$ the time step
and $\theta_{i}(t)$ an external field used to define the response. The
parallel dynamics is

$$a_{i}(t+1)=a_{i}(t)+\gamma\left[-a_{i}(t)+\sum_{j\neq i}J_{ij}x_{j}(t)+\theta_{i}(t)\right].$$

(4)

The external field $\theta_{i}(t)$ is set to zero after differentiation.
We use $a_{i}(0)=0$ and prescribe a binary initial state with
$s_{i}(0)=x_{i}(0)=s_{i}^{0}$. For $t\geq 1$, the output and binary readout are

$$x_{i}(t)=f[a_{i}(t)],\qquad s_{i}(t)=\operatorname{sign}[a_{i}(t)].$$

(5)

We use $\operatorname{sign}(0)=+1$.
The nonmonotonic transfer function is

$$f(a)=\frac{1-e^{-ca}}{1+e^{-ca}}\frac{1+\kappa e^{c^{\prime}(|a|-h)}}{1+e^{c^{\prime}(|a|-h)}}.$$

(6)
```

## Remarks

- The source writes the discrete time as `t`, the transfer output as `x_i(t)`, the binary readout as `s_i(t)` and the transfer function as `f`; here the discrete time is $\tau$, the transfer output is $\chi_i(\tau)$, the binary state is $\varepsilon_i(\tau)$, and the transfer function is $\psi$.
- The source sets the external field `\theta_i(t)` to zero after differentiating with respect to it; the dynamics above omits it.
- Unless stated otherwise the source uses `(c, c', h, \kappa) = (50, 15, 0.5, -0.5)` and $\gamma = 0.1$ (its Section II). The symbols `c`, `c'`, `h` and `\kappa` are parameters of the transfer function in that equation.
- The Hebbian couplings are those of Eq. (3) of [[callegaris2026dmft]], built from the stored patterns.
