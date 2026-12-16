---
type: result
summary: "A basis returned by the Option Keyboard Basis can represent the optimal policy for a nonlinear reward whenever each state's optimal action matches some linear-reward optimal policy's action."
rigor: proved
kind: proposition
provenance: published
source: "[[alegre2025constructing]]"
locator: "Section 4.2, Proposition 4.4; Appendix A.4"
assumes: ["[[Discounted Markov decision process]]", "[[Rewards are linear in fixed features]]", "[[Exact option-keyboard oracles]]"]
independent-of: [data, initialization, objective, regime]
about: ["[[Generalization across reward functions]]"]
uses: ["[[Option keyboard]]", "[[Convex coverage set]]"]
proof-uses: ["[[Option Keyboard Basis is optimal for every linear task]]"]
review: draft
---

Let $\Pi_k$ be a base-policy set returned by the Option Keyboard Basis on a [[Rewards are linear in fixed features|linear reward family]] with feature map $\xi$. Let $r$ be any reward function, possibly nonlinear in $\xi$. Suppose that for every state $s\in\mathcal{S}$ there exists a weight vector $\zeta$ such that an optimal policy $g^\star_r$ for reward $r$ and an optimal policy $g^\star_\zeta$ for the linear task $\zeta$ satisfy $g^\star_r(s)=g^\star_\zeta(s)$. Then the [[Option keyboard]] over $\Pi_k$ can represent $g^\star_r$, that is, there exists a meta-policy $\omega$ whose option keyboard policy is optimal for $r$.

```quote
#### Proposition 4.4 .

Let $\Pi_{k}$ be the set of policies learned by OKB (Alg. 1) when solving tasks that are linearly expressible in terms of reward features $\bm{\mathbf{\phi}}(s,a)\in\mathbb{R}^{d}$. Let $r$ be an arbitrary reward function that is non-linear with respect to $\bm{\mathbf{\phi}}$. Suppose the optimal policy for $r$ can be expressed by alternating, as a function of the state, between policies in the CCS induced by $\bm{\mathbf{\phi}}$. That is, suppose that for all $s\in\mathcal{S}$, there exists a policy $\pi^{*}_{\bm{\mathbf{w}}}$ (optimal for some $\bm{\mathbf{w}}\in\mathcal{W}$) such that $\pi^{*}_{r}(s)=\pi^{*}_{\bm{\mathbf{w}}}(s)$. Then, the OK can represent the optimal policy for $r$ using the set of base policies $\Pi_{k}$; i.e., $\pi^{*}_{r}\in\Pi^{\textup{OK}}(\Pi_{k})$.
```

> [!notation]
> - $\Pi_k$ — the base-policy set returned by the Option Keyboard Basis.
> - $\xi$ — the fixed feature map.
> - $r$ — a possibly nonlinear reward function.
> - $\zeta$ — a weight vector of the linear reward family.
> - $g^\star_r$ — an optimal policy for the nonlinear reward $r$; $g^\star_\zeta$ is an optimal policy for the linear task with weight $\zeta$.
> - $\omega$ — a meta-policy of the option keyboard.

## Proof

For each state $s$, choose a weight $\zeta(s)$ such that $g^\star_r(s)$ is an optimal action for the linear task $\zeta(s)$. By [[Option Keyboard Basis is optimal for every linear task]], every linear optimal policy is expressible by the option keyboard over $\Pi_k$, so a meta-policy can select at each state the weighting that realizes the action of $g^\star_\zeta(s)=g^\star_r(s)$. Hence the composed option keyboard agrees with the optimal policy of $r$ at every state.

## Remarks

- The source stresses that the condition is on the optimal policy, not on the reward: a task whose reward lies outside the feature span can still be solved optimally when its optimal actions are drawn from linear-reward optimal policies state by state.
- The proof inherits the oracle assumptions of [[Option Keyboard Basis is optimal for every linear task]].
