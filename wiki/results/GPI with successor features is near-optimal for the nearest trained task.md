---
type: result
summary: "In a linear reward family, generalized policy improvement on a new weight vector is bounded by its distance to the nearest trained weight vector plus approximation error."
rigor: proved
kind: theorem
provenance: published
source: "[[barreto2017successor]]"
locator: "Section 4.2, Theorem 2, Equations (9) and (10)"
assumes: ["[[Discounted Markov decision process]]", "[[All stationary policies]]", "[[Rewards are linear in fixed features]]"]
independent-of: [data, initialization, algorithm, regime]
about: ["[[Generalization across reward functions]]"]
uses: ["[[Successor features]]"]
review: draft
---

Let tasks $j=1,\dots,n$ have weight vectors $\zeta_j$ in a [[Rewards are linear in fixed features|linear reward family]] with feature map $\xi$, and let $g_j^\star$ be an optimal policy for task $\zeta_j$. For a task $\zeta_i$, let $Q^{g_j^\star}_{\zeta_i}$ be the action-value function of $g_j^\star$ when executed under reward $r_{\zeta_i}$, and let $\tilde Q^{g_j^\star}_{\zeta_i}$ satisfy $\lvert Q^{g_j^\star}_{\zeta_i}(s,a)-\tilde Q^{g_j^\star}_{\zeta_i}(s,a)\rvert\leq\varepsilon$ for all $s,a$ and $j$. Let $g$ be greedy with respect to $\max_j\tilde Q^{g_j^\star}_{\zeta_i}$. With $\xi_{\max}=\max_{s,a}\lVert\xi(s,a)\rVert$,

$$Q^{g_i^\star}_{\zeta_i}(s,a)-Q^{g}_{\zeta_i}(s,a)\leq\frac{2}{1-\gamma}\left(\xi_{\max}\min_j\lVert\zeta_i-\zeta_j\rVert+\varepsilon\right).$$

```quote
#### Theorem 2 .

Let $M_{i}\in\mathcal{M}^{\phi}$ and let $Q^{{}_{\pi_{j}^{*}}}_{i}$ be the action-value function of an optimal
policy of $M_{j}\in\mathcal{M}^{\phi}$ when executed in $M_{i}$. Given approximations
$\{\tilde{Q}^{\pi_{1}^{*}}_{i},\tilde{Q}^{\pi_{2}^{*}}_{i},...,\tilde{Q}^{\pi_{n}^{*}}_{i}\}$ such that

$$\left|Q^{{}_{\pi_{j}^{*}}}_{i}(s,a)-\tilde{Q}^{{}_{\pi_{j}^{*}}}_{i}(s,a)\right|\leq\epsilon$$

(9)

for all $s\in\mathcal{S}$, $a\in\mathcal{A}$, and $j\in\{1,2,...,n\}$,
let
$\pi(s)\in\mathop{\mathrm{argmax}}_{a}\max_{j}\tilde{Q}^{{}_{\pi_{j}^{*}}}_{i}(s,a).$
Finally, let $\boldsymbol{\mathrm{\phi}}_{\max}=\max_{s,a}||\boldsymbol{\mathrm{\phi}}(s,a)||$, where $||\cdot||$ is
the norm induced by the inner product adopted. Then,

$$Q^{{}_{\pi_{i}^{*}}}_{i}(s,a)-Q^{\pi}_{i}(s,a)\leq\dfrac{2}{1-\gamma}\left(\boldsymbol{\mathrm{\phi}}_{\max}\,\mathrm{min}_{j}||\boldsymbol{\mathrm{w}}_{i}-\boldsymbol{\mathrm{w}}_{j}||+\epsilon\right).$$

(10)
```

> [!notation]
> - $\zeta_i$ — the weight vector of task $i$.
> - $g_i^\star$ — an optimal policy for task $\zeta_i$.
> - $Q^{g_j^\star}_{\zeta_i}$ — the action-value function of $g_j^\star$ on task $\zeta_i$.
> - $\tilde Q^{g_j^\star}_{\zeta_i}$ — an approximation of that action-value function.
> - $\xi_{\max}$ — the maximum Euclidean norm of the feature vector over state-action pairs.

## Proof

The source obtains the bound by combining [[Generalized policy improvement with approximate values]] with the successor-feature representation $Q^{g_j^\star}_{\zeta_i}(s,a)=\psi^{g_j^\star}(s,a)^\top\zeta_i$, writing the difference between $\zeta_i$ and $\zeta_j$, and bounding the successor features by $\xi_{\max}/(1-\gamma)$.

## Remarks

- The source shows the loss is a multiple of the Euclidean distance from the target weight vector to the closest weight vector for which a policy was trained, and notes the bound depends on the chosen feature map.
- The bound can vanish without any approximation error only if every target weight vector is one of the trained weights; it does not bound how many tasks are needed to cover a continuous weight set.
