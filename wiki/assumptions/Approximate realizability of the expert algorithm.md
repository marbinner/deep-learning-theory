---
type: assumption
summary: Some algorithm in the algorithm class approximates the conditional expectation of the expert algorithm given the observed trajectory to small log-ratio error.
axis: architecture
source: "[[lin2023transformers]]"
locator: "Assumption A (Approximate realizability)"
review: draft
---

There exists an algorithm $\mathsf{Alg}_{\theta^\star}$ in the class $\{\mathsf{Alg}_\theta\}_{\theta\in\Psi}$ and a constant $\varepsilon_{\mathrm{real}} > 0$ such that, for every step $t\in[T]$, the expected log-ratio of the reduced expert algorithm $\overline{\mathsf{Alg}}_E$ to $\mathsf{Alg}_{\theta^\star}$ is at most $\varepsilon_{\mathrm{real}}$:

$$\log \mathbb{E}_{\mathsf{M}\sim\Lambda,\ \overline{D}_T\sim\mathbb{P}_{\mathsf{M}}^{\mathsf{Alg}_0,\mathsf{Alg}_E}}\!\left[\frac{\overline{\mathsf{Alg}}_E(\bar a_t\mid D_{t-1},s_t)}{\mathsf{Alg}_{\theta^\star}(\bar a_t\mid D_{t-1},s_t)}\right] \le \varepsilon_{\mathrm{real}}.$$

The condition restricts the function class: it says the class contains an algorithm that approximates the conditional expectation of the expert algorithm. The source states it without requiring the class to be induced by transformers.

```quote
#### Assumption A (Approximate realizability) .

There exists ${\theta^{*}}\in{\Theta}$ and ${\varepsilon}_{\sf real}>0$ such that for all $t\in[{T}]$,

$\displaystyle\log\mathbb{E}_{{\mathsf{M}}\sim{\Lambda},{\overline{D}}_{T}\sim\mathbb{P}_{{\mathsf{M}}}^{{\mathsf{Alg}}_{0},{\mathsf{Alg}}_{E}}}\Big[\frac{\overline{\mathsf{Alg}}_{{E}}({\overline{a}}_{t}|{D}_{t-1},{s}_{t})}{{\mathsf{Alg}}_{\theta^{*}}({\overline{a}}_{t}|{D}_{t-1},{s}_{t})}\Big]\leq{\varepsilon}_{\sf real}.$

(4)
```

> [!notation]
> - $\mathsf{Alg}$ — an algorithm in the class; $\mathsf{Alg}_0$ is the context algorithm and $\mathsf{Alg}_E$ the expert algorithm.
> - $E$ — the label of the expert algorithm.
> - $\Psi$ — the parameter space of the algorithm class; the source writes it `{\Theta}`.
> - $\theta^\star$ — a parameter of the algorithm in the class that approximates the reduced expert algorithm; the source writes it `\theta^{*}`.
> - $\varepsilon_{\mathrm{real}}$ — the tolerance of approximate realizability, in the source written `\varepsilon_{\sf real}`.
> - $\overline{\mathsf{Alg}}_E(\cdot\mid D_{t-1},s_t)$ — the reduced expert algorithm: the conditional expectation of the expert algorithm given the observed trajectory and current state.
> - $\overline{D}_T$ — the augmented trajectory consisting of $D_T$ and the expert actions, in the source written `\overline{D}_{T}`.
> - $D_t$ — the partial trajectory of states, actions and rewards up to step $t$; the source writes it `D_{t}`.
> - $T$ — the number of rounds or steps of a trajectory.
> - $s_t$ — the state at step $t$ of the trajectory.
> - $a_t$ — the action at step $t$.
> - $\mathsf{M}$ — a decision-making environment.
> - $\Lambda$ — the prior over environments.

## Remarks

- The source defines the reduced expert algorithm as the conditional expectation of the expert algorithm given the observed trajectory and current state, in its Section 2. The concept is also called model realizability in the source abstract; the assumption itself is a realizability condition on the algorithm class, not on a model of the environment's transition kernel.
- The source's Theorem 6 uses this condition together with a covering number of the algorithm class and the distribution ratio between the expert and context algorithms.
- This condition is stated for the function class of algorithms; the mapping to the wiki's architecture axis follows the wiki's convention for realizability conditions on a model or function class.
