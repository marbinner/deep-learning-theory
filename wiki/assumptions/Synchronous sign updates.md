---
type: assumption
summary: All units of the network are updated simultaneously at discrete times, each to the sign of the field that the other units give it.
axis: algorithm
models: ["[[Hopfield network]]"]
source: "[[toya2000bistability]]"
locator: "Section II, Eq. (1) and Section IV"
review: draft
---

The network is updated with **synchronous sign updates**: at each discrete time $\tau$ all units are updated together from the state at the previous step, by

$$\omega_i(\tau+1) = F\!\left(\sum_{j \ne i} J_{ij} \omega_j(\tau)\right), \qquad F = \operatorname{sign},$$

where $\omega_i(\tau) \in \{-1, +1\}$ is the state of unit $i$ at time $\tau$ and $J_{ij}$ is the symmetric coupling from unit $j$ to unit $i$.

> [!notation]
> - $N$ — the number of neurons of the network.
> - $\tau$ — the discrete time step of the dynamics.
> - $\omega_i(\tau)$ — the state of neuron $i$ at time $\tau$.
> - $J_{ij}$ — the coupling from neuron $j$ to neuron $i$.
> - $F$ — the output function of a neuron; here the sign function.
> - $\operatorname{sign}$ — the sign function: $+1$ on a non-negative argument and $-1$ on a negative one; the source uses `sgn`.

```quote
Let us consider a recurrent neural network consisting of $N$ neurons
with an output function $F(\cdot)$. We employ the synchronous dynamics,

$\displaystyle x_{i}^{t+1}$
$\displaystyle=$
$\displaystyle F(\sum_{j\neq i}^{N}J_{ij}x_{j}^{t}),$

(1)

where $x_{i}^{t}$ represents a state of the $i$-th neuron at discrete time
$t$, and discuss the case of the thermodynamics limit ($N\rightarrow\infty$).
$J_{ij}$ in the above equation denotes a synaptic coupling from the $j$-th neuron to the
$i$-th neuron.
[...]
We discuss the case where $F(\cdot)=\mbox{sgn}(\cdot)$ defined by

$\displaystyle\mbox{sgn}(u)$
$\displaystyle=$
$\displaystyle\left\{\begin{array}[]{ll}1&(u\geq 0)\\
-1&(u<0)\end{array}\right..$
```

## Remarks

- The source writes the state as `x_i^t` and the discrete time as `t`; here the state is $\omega_i(\tau)$ and the discrete time is $\tau$.
- The source states the synchronous update for a general output function $F$ and then analyses the sign case $F = \operatorname{sign}$ in its results (Section IV).
- This is not the asynchronous update of [[Asynchronous sign updates]], in which one unit changes at a time; here every unit changes together.
