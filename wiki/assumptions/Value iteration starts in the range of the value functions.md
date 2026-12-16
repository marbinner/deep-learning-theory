---
type: assumption
summary: "The value-iteration iterates start inside the range of the value functions, $V_0(s), Q_0(s,a)\\in[0,(1-\\gamma)^{-1}]$."
axis: initialization
source: "[[belomestny2026mathematical]]"
locator: "Section 3.2, Proposition 3; Equation (3.20)"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

In a [[Discounted Markov decision process]] with rewards in $[0,1]$, value iteration and Q-value iteration start from an initial value function and action-value function inside the range of the value functions: $V_0(s), Q_0(s,a)\in\left[0,\frac{1}{1-\gamma}\right]$ at every state and state-action pair.

```quote
Before stating the convergence result, note that if rewards are bounded in $[0,1]$, then for every policy $\pi$ the corresponding value functions satisfy

$$V^{\pi}(s)\in\left[0,\frac{1}{1-\gamma}\right],\qquad Q^{\pi}(s,a)\in\left[0,\frac{1}{1-\gamma}\right].$$

(3.20)

The same bound holds for $V^{\star}$ and $Q^{\star}$. [...]
[...]

#### Proposition 3 .

If $V_{0}(s),Q_{0}(s,a)\in\left[0,\frac{1}{1-\gamma}\right]$, then it holds for VI and QVI

$$\|V_{k}-V^{\star}\|_{\infty}\leq\frac{\gamma^{k}}{1-\gamma},\quad\|Q_{k}-{Q}^{\star}\|_{\infty}\leq\frac{\gamma^{k}}{1-\gamma}\;.
$$
```

## Remarks

- The condition is on the starting point of the iteration, not on the contraction: the Bellman operators contract every pair of value functions whatever the start (Section 3.1.1, "Bellman Operators"), and only the geometric rate $\gamma^k/(1-\gamma)$ of Proposition 3 needs the start inside the value range, because the proof iterates the contraction from $\lVert V_0-V^\star\rVert_\infty\le(1-\gamma)^{-1}$.
- The zero function lies in the range, so the usual choice $V_0=Q_0=0$ meets the condition.
