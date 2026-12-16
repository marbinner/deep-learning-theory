---
type: assumption
summary: "Every action in every state leads to a single next state with probability one, so the transition kernel is deterministic."
axis: data
source: "[[alver2022constructing]]"
locator: "Section 3, Problem Formulation"
review: draft
---

The environment is a [[Discounted Markov decision process]] whose transition kernel is deterministic: for every state $s$ and action $a$ there is a single next state $s'$ with $P(s'\mid s,a)=1$.

```quote
Problem Formulation. Given a set of MDPs $\mathcal{M}_{\phi}$ with deterministic transition functions and a SIF, we want to construct a set of $n$ policies $\Pi^{n}=\{\pi_{i}\}_{i=1}^{n}$, such that the performance of the policy $\smash{\pi_{\Pi^{n}}^{\textnormal{GPI}}}$ obtained by performing GPI on that set will maximize (6) for all rewards $r_{\mathbf{w}}$, where $\mathbf{w}\in\mathcal{W}$.
[...]
In general, having a SIP in a set of MDPs with stochastic transition functions is not possible, as the stochasticity can prevent (8) from holding. Thus, the assumption of a set of MDPs with deterministic transition functions is critical to our analysis.
```

## Remarks

- The source assumes deterministic transitions together with a set of independent features and restricts task weights to the surface of the Euclidean ball. Determinism is used because a set of independent policies need not exist with stochastic transitions.
