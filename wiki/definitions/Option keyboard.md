---
type: definition
kind: procedure
summary: "A policy that at each state and task maximises over a set of base policies a weighted combination of their successor features, with weights chosen by a meta-policy."
source: "[[alegre2025constructing]]"
locator: "Section 2.4, Equation (4); Section 3, Equation (7)"
uses: ["[[Successor features]]"]
review: draft
---

Let $\Pi$ be a set of base policies with [[Successor features]] $\psi^g$ and let $\mathcal{W}$ be the set of task weight vectors. An **option keyboard** is specified by a meta-policy $\omega:\mathcal{S}\times\mathcal{W}\to\mathbb{R}^m$, which selects a weight vector at each state and task. Its policy for task weight $\zeta\in\mathcal{W}$ is

$$g^{\mathrm{OK}}_{\omega}(s,\zeta;\Pi)\in\arg\max_{a\in\mathcal{A}}\max_{g\in\Pi}\psi^g(s,a)^\top\omega(s,\zeta).$$

```quote
We start by extending the definition of the OK (Eq. (4)) to include the description of the task being solved, $\bm{\mathbf{w}}\in\mathcal{W}$, as one of its arguments.
That is, we consider meta-policies $\omega:\mathcal{S}\times\mathcal{W}\to\mathcal{Z}$, and OK policies defined as

$$\pi^{\text{OK}}_{\omega}(s,\bm{\mathbf{w}};\Pi)\triangleq\argmax_{a\in\mathcal{A}}\max_{\pi\in\Pi}\bm{\mathbf{\psi}}^{\pi}(s,a)\cdot\omega(s,\bm{\mathbf{w}}).$$

(7)

The meta-policy $\omega(s,\bm{\mathbf{w}})$ enables the OK to decompose the optimal policy for a task $\bm{\mathbf{w}}$ by dynamically assigning state-dependent linear weights to the SFs of its various base policies. Note that if $\omega(s,\bm{\mathbf{w}})=\bm{\mathbf{w}}$ for all $s\in\mathcal{S}$, we recover GPI.
```

> [!notation]
> - $\Pi$ — a set of base policies.
> - $\mathcal{W}$ — the set of task weight vectors over which tasks range.
> - $\omega$ — the meta-policy: a map from a state and a task weight vector to a weight vector in $\mathbb{R}^m$.
> - $g^{\mathrm{OK}}_\omega$ — the option keyboard policy with meta-policy $\omega$.

## Remarks

- The source writes the option keyboard policy as `\pi^{\text{OK}}_{\omega}`, a base policy set as `\Pi`, and the task weight as `\bm{\mathbf{w}}`; this note writes $g^{\mathrm{OK}}_\omega$, $\Pi$, and $\zeta$, because $\pi$ is the circle constant. The source takes the meta-policy to output a unit vector without loss of generality; this note allows any vector in $\mathbb{R}^m$.
- If $\omega(s,\zeta)=\zeta$ for every state, the option keyboard reduces to generalized policy improvement with the successor features of the base policies.
