---
type: result
summary: "Under deterministic transitions, a set of independent features and one independent policy per feature, generalized policy improvement maximizes expected total reward for every linear task."
rigor: proved
kind: theorem
provenance: published
source: "[[alver2022constructing]]"
locator: "Section 3, Theorem 1, Equation (7); Appendix A"
assumes: ["[[Discounted Markov decision process]]", "[[Deterministic Markov decision process transitions]]", "[[Set of independent features]]", "[[Set of independent policies]]", "[[Expected total reward criterion]]", "[[Rewards are linear in fixed features]]"]
independent-of: [initialization, regime]
about: ["[[Generalization across reward functions]]"]
uses: ["[[Successor features]]"]
review: draft
---

Let $\{\chi_i\}_{i=1}^m$ be a [[Set of independent features]], let $\Pi=\{g_i\}_{i=1}^m$ be a [[Set of independent policies]] induced by them, and let $g_{\mathrm{GPI}}$ be the policy that at each state chooses

$$g_{\mathrm{GPI}}(s)\in\arg\max_{a\in\mathcal{A}}\max_{g_i\in\Pi}Q^{g_i}_{r_\zeta}(s,a)$$

for the task reward $r_\zeta$. Then, for every weight vector $\zeta$ in the linear reward family, $g_{\mathrm{GPI}}$ maximizes the [[Expected total reward criterion|expected total reward]] $J(g,\zeta)$ over policies.

```quote
#### Theorem 1 .

Let $\Phi$ be a SIF and let $\Pi$ be a SIP induced by each of the features in $\Phi$. Then, the GPI policy $\pi_{\Pi}^{\textnormal{GPI}}$ is a solution to the optimization problem defined in (7).
```

> [!notation]
> - $\chi_i$ — the $i$-th independent feature.
> - $\Pi$ — the set of independent policies $g_i$.
> - $g_{\mathrm{GPI}}$ — the generalized policy improvement policy built from $\Pi$.
> - $J(g,\zeta)$ — the expected total reward of policy $g$ on task $\zeta$.

## Proof

The source proves in Appendix A that each policy $g_i$ in a set of independent policies collects only feature $i$ and no other feature, so its successor features vanish in all other coordinates. Therefore each action-value function $Q^{g_i}_{r_\zeta}$ is $w_i\psi^{g_i}_i$, and the GPI policy selects actions that collect every feature with positive weight, ignore those with zero weight, and avoid those with negative weight, which attains the maximum expected total reward of Equation (6).

## Remarks

- The guarantee is for the scalar expected total reward criterion; the source notes that this criterion does not distinguish policies that achieve the same total reward in different numbers of time steps.
- The source states that a set of independent policies need not exist with stochastic transitions, so determinism is critical to the theorem.
