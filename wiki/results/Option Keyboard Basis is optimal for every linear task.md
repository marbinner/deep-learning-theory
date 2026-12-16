---
type: result
summary: "Under exact policy and meta-policy oracles, the Option Keyboard Basis uses at most as many base policies as a convex coverage set and is optimal for every linear task."
rigor: proved
kind: theorem
provenance: published
source: "[[alegre2025constructing]]"
locator: "Section 4.2, Theorem 4.3; Appendix A.3"
assumes: ["[[Discounted Markov decision process]]", "[[All stationary policies]]", "[[Rewards are linear in fixed features]]", "[[Exact option-keyboard oracles]]"]
independent-of: [data, initialization, objective, regime]
about: ["[[Generalization across reward functions]]"]
uses: ["[[Option keyboard]]", "[[Convex coverage set]]"]
review: draft
---

Consider a [[Rewards are linear in fixed features|linear reward family]] with task weights $\zeta$ in a set $\mathcal{W}$ of convex combinations of features. Under the [[Exact option-keyboard oracles]] assumptions, the Option Keyboard Basis returns a finite set $\Pi_k$ of base policies and a meta-policy $\omega$ such that $\lvert\Pi_k\rvert\leq\lvert\mathrm{CCS}\rvert$, where $\mathrm{CCS}$ is the [[Convex coverage set]], and the [[Option keyboard]] policy $g^{\mathrm{OK}}_\omega(\cdot,\zeta;\Pi_k)$ is optimal for every task $r_\zeta=\xi^\top\zeta$. Consequently every successor-feature vector in the convex coverage set is achieved by a policy expressible by the option keyboard over $\Pi_k$.

```quote
#### Theorem 4.3 .

OKB returns a set of base policies, $\Pi_{k}$, and a meta-policy, $\omega$, such that $|\Pi_{k}|\leq|\mathrm{CCS}|$ and $\pi^{\text{OK}}_{\omega}(\cdot;\Pi_{k})$ is optimal for any task $M\in\mathcal{M}_{\text{lin}}^{\bm{\mathbf{\phi}}}$. This implies that $\mathrm{CCS}\subseteq\Psi^{\text{OK}}(\Pi_{k})$; i.e., the OK matches or exceeds the expressiveness of a CCS and ensures zero-shot optimality for all $M\in\mathcal{M}_{\text{lin}}^{\bm{\mathbf{\phi}}}$.
```

> [!notation]
> - $\zeta$ — a task weight vector.
> - $\mathcal{W}$ — the set of task weight vectors, taken as convex combinations of features.
> - $\Pi_k$ — the set of base policies returned by the Option Keyboard Basis.
> - $\omega$ — the meta-policy returned with $\Pi_k$.
> - $g^{\mathrm{OK}}_\omega$ — the option keyboard policy induced by $\omega$.
> - $\mathrm{CCS}$ — the convex coverage set.
> - $\xi$ — the fixed reward feature map.

## Proof

The source proves in Appendix A.3 that the algorithm maintains a subset of a convex coverage set and tests all corner weights; by Lemma A.1 of the source, solving all corner weights means the expressible successor features contain the whole convex coverage set. The bound $\lvert\Pi_k\rvert\leq\lvert\mathrm{CCS}\rvert$ follows because dominated base policies are removed. The proof explicitly relies on Assumptions 1 and 2, that NewPolicy returns an exactly optimal policy and that TrainOK returns an optimal meta-policy whenever an optimal policy is expressible by the option keyboard.

## Remarks

- The theorem's guarantee depends on the exact oracles of [[Exact option-keyboard oracles]]; the source warns that without exactness the argument yields only approximate coverage sets.
- The source notes that the size of the convex coverage set can grow exponentially in the number of features, and the basis can be strictly smaller when a task can be solved by combining policies optimal for other tasks.
