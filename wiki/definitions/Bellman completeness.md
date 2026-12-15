---
type: definition
kind: property
summary: "The condition that the Bellman operator maps every function in the value-function class into an auxiliary class, or back into the same class."
axis: architecture
source: "[[chen2019information]]"
locator: "Assumption 3; Section 3.2"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

**Bellman completeness** is the condition that for every function $f$ in a value-function class $\mathcal{F}$, its Bellman backup $\mathcal{T}f$ belongs to a class $\mathcal{G}$:

$$\forall f\in\mathcal{F},\qquad \mathcal{T}f\in\mathcal{G},$$

where $\mathcal{T}$ is the Bellman optimality operator of a [[Discounted Markov decision process]], $(\mathcal{T}f)(s,a)=r(s,a)+\gamma\mathbb{E}_{s'\sim P(s,a)}[V_f(s')]$ with $V_f(s')=\max_{a'}f(s',a')$. When $\mathcal{G}=\mathcal{F}$, it says that $\mathcal{F}$ is closed under the Bellman operator.

```quote
Next, we introduce the assumption on the representation power of $\mathcal{F}$ and $\mathcal{G}$.

#### Assumption 2 (Realizability) .

$Q^{\star}\in\mathcal{F}$.

(When this holds approximately, we measure violation by $\epsilon_{\mathcal{F}}:=\inf_{f\in\mathcal{F}}\|f-\mathcal{T}f\|_{2,\mu}^{2}$.)

#### Assumption 3 (Completeness) .

$\forall f\in\mathcal{F}$, $\mathcal{T}f\in\mathcal{G}$.

(When this holds approximately, we measure violation by $\epsilon_{\mathcal{F},\mathcal{G}}:=\sup_{f\in\mathcal{F}}\inf_{g\in\mathcal{G}}\|g-\mathcal{T}f\|_{2,\mu}^{2}$.)

These assumptions lead to finite sample guarantees for both the minimax algorithm and FQI. For FQI, since $\mathcal{G}=\mathcal{F}$, Assumption 3 essentially states that $\mathcal{F}$ is closed under operator $\mathcal{T}$, hence ‘‘completeness’’.
```

> [!notation]
> - $\mathcal{G}$ — the auxiliary class of Bellman backups.
> - $\mathcal{T}$ — the Bellman optimality operator.
> - $V_f$ — the greedy value `V_f(s')=\max_{a'}f(s',a')` induced by `f`.
## Remarks

- For a finite class $\mathcal{F}=\mathcal{G}$, the source notes that completeness implies realizability, but completeness is not monotone in $\mathcal{F}$: adding functions to the class may break it.
- The source calls the approximate violation of completeness `\varepsilon_{\mathcal{F},\mathcal{G}}`, the supremum over $f\in\mathcal{F}$ of the squared distance from $\mathcal{T}f$ to $\mathcal{G}$ in the batch $L^2$ norm; for $\mathcal{F}=\mathcal{G}$ it is the inherent Bellman error.
- For piecewise-constant classes under a state abstraction, completeness is equivalent to bisimulation of the abstraction (Proposition 9 of the source).