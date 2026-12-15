---
type: assumption
summary: "The probability under the optimal policy's occupancy that an action's value lies within a small distance of the optimal action's value decays as a power of that distance."
axis: target
source: "[[uehara2023offline]]"
locator: "Assumption 7"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

The optimal action-value function $q^\star$ of a [[Discounted Markov decision process]] has a **soft margin** with constants $\tau_0>0$ and $\kappa\in(0,\infty]$ when, for every alternative action $a'$ and every $\tau>0$,

$$\mathbb{P}_{s\sim \nu_{g^\star,\mu_0}}\bigl(0<\lvert q^\star(s,g^\star(s))-q^\star(s,a')\rvert<t\bigr)\leq\left(\frac{t}{\tau_0}\right)^\kappa,$$

where $\nu_{g^\star,\mu_0}$ is the discounted state occupancy of an optimal policy $g^\star$ starting from the initial distribution $\mu_0$.

```quote
#### Assumption 7 (Soft margin) .

For any $a^{\prime}\in\mathcal{A}$, there exists $t_{0}\in\mathbb{R}^{+},\beta\in(0,\infty]$ such that

$\displaystyle\mathbb{P}_{s\sim d_{{\pi^{\star},\mu_{0}}}}(0<|q^{\star}(s,\pi^{\star}(s))-q^{\star}(s,a^{\prime})|<t)\leq(t/t_{0})^{\beta}$

for any $t>0$. Here, we use the convention $x^{\infty}=0$ if $0<x<1$ and $x^{\infty}=\infty$ if $x>1$.
```

> [!notation]
> - $q^\star$ — the optimal action-value function.
> - $g^\star$ — an optimal deterministic policy
> - $\nu_{g^\star,\mu_0}$ — the discounted state occupancy of `g^\star` from `\mu_0`.
> - $a'$ — an action alternative to the optimal action at a state.
> - $\tau_0$ — the scale of the margin
> - $\kappa$ — the exponent of the soft margin, in `(0,\infty]`
> - $\tau$ — a distance from the optimal action value.

## Remarks

- The source writes the policy as `\pi^{\star}`; this note writes $g^\star$ because $\pi$ is the wiki's circle constant.
- A hard margin — a positive gap between the best and every other action — satisfies the condition with $\kappa=\infty$, and the source notes that the soft margin is more general and holds in continuous-state settings where a gap generally does not.
- The source writes the exponent as `\beta`; this note writes it $\kappa$ because the letter beta is used for the behavior policy in the results that use the condition. The exponent enters the sample complexity of [[Minimax Q-learning learns under partial coverage and a soft margin]]; the probability is over the state only, not over actions.