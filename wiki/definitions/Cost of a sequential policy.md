---
type: definition
kind: quantity
summary: The expected total cost of the actions a policy takes over a horizon of T steps, under the distribution of states that the policy itself induces.
source: "[[ross2011reduction]]"
locator: "Section 2"
review: draft
---

The **cost of a sequential policy** is the expected total cost of the actions that a policy takes over a horizon of $T$ steps, where the state at each step is drawn from the distribution that the policy itself induces. With $c(s,a)$ the expected immediate cost of action $a$ in state $s$, $g$ a policy and $\nu^t_g$ the distribution of states at step $t$ when $g$ is followed from the first step, the cost is

$$J(g) = \sum_{t \in [T]} \mathbb{E}_{s \sim \nu^t_g}\bigl[ c_g(s) \bigr], \qquad c_g(s) = \mathbb{E}_{a \sim g(s)}\bigl[ c(s,a) \bigr],$$

so that the expectation at each step is over the states that the policy's own earlier actions have brought about.

```quote
We denote by $\Pi$ the class of policies the learner is considering and $T$ the task horizon. For any policy $\pi$, we let $d^{t}_{\pi}$ denote the distribution of states at time $t$ if the learner executed policy $\pi$ from time step $1$ to $t-1$. Furthermore, we denote $d_{\pi}=\frac{1}{T}\sum_{t=1}^{T}d^{t}_{\pi}$ the average distribution of states if we follow policy $\pi$ for $T$ steps. Given a state $s$, we denote $C(s,a)$ the expected immediate cost of performing action $a$ in state $s$ for the task we are considering and denote $C_{\pi}(s)=\mathbb{E}_{a\sim\pi(s)}[C(s,a)]$ the expected immediate cost of $\pi$ in $s$. We assume $C$ is bounded in $[0,1]$. The total cost of executing policy $\pi$ for $T$-steps (i.e., the cost-to-go) is denoted $J(\pi)=\sum_{t=1}^{T}\mathbb{E}_{s\sim d^{t}_{\pi}}[C_{\pi}(s)]=T\mathbb{E}_{s\sim d_{\pi}}[C_{\pi}(s)]$.
```

> [!notation]
> - $T$ — the horizon: the number of steps of a generation, or the number of tokens of a response.
> - $g$ — a policy: a rule that chooses an action at each state.
> - $s$ — a state of the sequential decision problem.
> - $a$ — an action.
> - $c(s,a)$ — the expected immediate cost of action $a$ in state $s$.
> - $\nu_g$ — the distribution of states that policy $g$ induces over the horizon; $\nu^t_g$ is its distribution at step $t$.
> - $J(g)$ — the cost of policy $g$ over the horizon.

## Remarks

- The source writes the policy as `π`, the state distribution as `d^t_π`, and the cost as `J(π)`; this note writes them $g$, $\nu^t_g$ and $J(g)$, because $\pi$ is the wiki's circle constant.
- The source also defines the average distribution over the horizon and writes the cost as $T$ times the expected cost under it; the two forms agree.
- The cost is measured under the policy's own distribution of states, which is what makes it different from the loss that the policy attains on the states of an expert. The two coincide only if the policy and the expert visit the same states.
