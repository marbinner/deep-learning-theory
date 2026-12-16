---
type: result
summary: "Greedily acting on approximate action-value functions of several policies loses at most twice the approximation error over one minus the discount relative to the best of them."
rigor: proved
kind: theorem
provenance: published
source: "[[barreto2017successor]]"
locator: "Section 4.1, Theorem 1, Equations (6) to (8)"
assumes: ["[[Discounted Markov decision process]]", "[[All stationary policies]]"]
independent-of: [data, initialization, algorithm, regime]
about: ["[[Generalization across reward functions]]"]
review: draft
---

Let $g_1,\dots,g_n$ be policies and let $\tilde Q^{g_i}$ be approximations of their action-value functions satisfying $\lvert Q^{g_i}(s,a)-\tilde Q^{g_i}(s,a)\rvert\leq\varepsilon$ for all $s\in\mathcal{S}$, $a\in\mathcal{A}$ and $i\in\{1,\dots,n\}$. Let $g$ be the greedy policy with respect to the maximum of these approximations, $g(s)\in\arg\max_{a}\max_i \tilde Q^{g_i}(s,a)$. Then

$$Q^g(s,a)\geq\max_i Q^{g_i}(s,a)-\frac{2\varepsilon}{1-\gamma}$$

for all $s\in\mathcal{S}$ and $a\in\mathcal{A}$.

```quote
#### Theorem 1 .

(Generalized Policy Improvement) Let $\pi_{1}$, $\pi_{2}$, …, $\pi_{n}$ be $n$
decision policies and
let $\tilde{Q}^{\pi_{1}}$, $\tilde{Q}^{\pi_{2}}$, …, $\tilde{Q}^{\pi_{n}}$ be approximations of their
respective action-value functions
such that

$$|Q^{\pi_{i}}(s,a)-\tilde{Q}^{\pi_{i}}(s,a)|\leq\epsilon\,\text{ for all }s\in\mathcal{S},a\in\mathcal{A},\text{ and }i\in\{1,2,...,n\}.$$

(6)

Define

$${\pi}(s)\in\mathop{\mathrm{argmax}}_{a}\max_{i}\tilde{Q}^{\pi_{i}}(s,a).$$

(7)

Then,

$$Q^{\pi}(s,a)\geq\max_{i}Q^{\pi_{i}}(s,a)-\dfrac{2}{1-\gamma}\epsilon$$

(8)

for any $s\in\mathcal{S}$ and $a\in\mathcal{A}$,
where $Q^{\pi}$ is the action-value function of ${\pi}$.
```

> [!notation]
> - $g_i$ — the $i$-th policy in the base set; $g$ denotes the greedy policy.
> - $\tilde Q^{g_i}$ — an approximation of the action-value function of $g_i$.
> - $\varepsilon$ — the uniform bound on the action-value approximation error.

## Proof

The source proves the result in the supplementary material by unrolling the Bellman equation for $Q^g$ and comparing its greedy action with the approximate values, giving two copies of the error each amplified by the geometric series over $1-\gamma$.

## Remarks

- With $\varepsilon=0$, the policy $g$ is no worse than every policy in the set; with approximation error, the bound matches the familiar $2\varepsilon/(1-\gamma)$ loss.
- The theorem requires no linear structure in the rewards and no particular method for producing the approximations; it applies to any set of stationary policies in the discounted MDP.
