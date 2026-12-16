---
type: result
summary: "In a finite discounted MDP with rewards in [0,1], the Bellman policy and optimality operators are gamma-contractions in the supremum norm, so their fixed points exist, are unique, and value iteration converges to them geometrically."
rigor: proved
kind: theorem
provenance: published
source: "[[belomestny2026mathematical]]"
locator: "Section 3.1, Equations (3.8)-(3.14); Proposition 3"
assumes: ["[[Discounted Markov decision process]]", "[[Value iteration starts in the range of the value functions]]"]
independent-of: [data, architecture, objective, algorithm, regime]
shows: []
quantity: []
uses: []
models: []
architectures: []
review: draft
---

Let $M$ be a finite [[Discounted Markov decision process]] with rewards in $[0,1]$ and discount factor $\gamma\in(0,1)$. For a policy $g$, the Bellman policy operator $\mathcal{T}_g$ and the Bellman optimality operator $\mathcal{T}$ satisfy

$$\lVert \mathcal{T}_g v_1-\mathcal{T}_g v_2\lVert _\infty\leq\gamma\lVert v_1-v_2\lVert _\infty,\qquad \lVert \mathcal{T}q_1-\mathcal{T}q_2\lVert _\infty\leq\gamma\lVert q_1-q_2\lVert _\infty$$

for every pair of value functions $v_1,v_2$ and action-value functions $q_1,q_2$. By Banach's fixed-point theorem each has a unique fixed point: $V^g$ and $Q^g$ for $\mathcal{T}_g$, and $V^\star$ and $Q^\star$ for $\mathcal{T}$, and the iterations $v_{k+1}=\mathcal{T}v_k$ (value iteration) converge to $V^\star$ with

$$\lVert v_k-V^\star\lVert _\infty\leq\frac{\gamma^k}{1-\gamma}$$

when $v_0$ lies in the range of the value functions.

```quote
Hence, $V^{\pi}$ and $Q^{\pi}$ are fixed points of their respective Bellman operators [77].
Moreover, $\mathcal{B}^{\pi}$ and $\mathcal{B}_{\pi}$ are $\gamma$-contractions in the $\ell_{\infty}$-norm. [...] Due to Banach’s fixed-point theorem, the contraction property guarantees the existence and uniqueness of the fixed points, as well as the convergence of iterative procedures $V_{k+1}=\mathcal{B}_{\pi}V_{k}$ and $Q_{k+1}=\mathcal{B}^{\pi}Q_{k}$ to $V^{\pi}$ and $Q^{\pi}$, respectively [77, Theorem 6.2.3].
[...]
Similarly to operators $\mathcal{B}^{\pi}$ and $\mathcal{B}_{\pi}$ defined in (3.8), the optimality operators are also $\gamma$-contractions [77, Proposition 6.2.4], i.e.,
[...]
By the Banach’s fixed-point theorem, this implies existence and uniqueness of the solutions to the equations
[...]
referred to as the Bellman optimality equations.
[...]
#### Proposition 3 .
If $V_{0}(s),Q_{0}(s,a)\in\left[0,\frac{1}{1-\gamma}\right]$, then it holds for VI and QVI
$$\lVert V_{k}-V^{\star}\lVert _{\infty}\leq\frac{\gamma^{k}}{1-\gamma},\quad\lVert Q_{k}-{Q}^{\star}\lVert _{\infty}\leq\frac{\gamma^{k}}{1-\gamma}\;.
$$
```

> [!notation]
> - $\mathcal{T}_g$ — the Bellman policy operator of `g`: `(T_g v)(s) = r_g(s) + gamma * sum_s' P(s'|s) v(s')`, with `r_g` and `P` the reward and transition under `g`.
> - $v_k$ — the `k`-th value iteration iterate: a function on the states, the value estimate after `k` applications of the operator.
> - $q_k$ — an action-value function in the contraction; the `k`-th Q-value iteration iterate is written the same way.
> - $\varepsilon$ — the accuracy of an action-value function near `Q^\star`.

## Proof

The source proves the contraction of the policy operator directly from the triangle inequality and the fact that the induced kernel is a probability distribution (Section 3.1.1), and cites Puterman (1994), Proposition 6.2.4, for the contraction of the optimality operators; the geometric bound of Proposition 3 follows by iterating the contraction from an initialization in $[0,1/(1-\gamma)]$.

## Remarks

- The contraction is in the supremum norm over the finite state and action spaces; the source's dynamic-programming chapter assumes finite spaces and deterministic rewards in $[0,1]$ (Section 3).
- The statement depends on none of the other parts of the setup: the data the learner observes (nothing, in the dynamic programming of the source), the architecture of the policy class, the objective and the algorithm are all free, so they are listed under `independent-of`. The Bellman operator is itself the object of the optimality problem, so it names no objective of its own.
- The geometric rate is the one part that is not free of the initialization: Proposition 3 states it for a start inside the value range, $V_0, Q_0 \in [0,(1-\gamma)^{-1}]$, because the proof iterates the contraction from $\lVert V_0-V^\star\rVert_\infty\le(1-\gamma)^{-1}$. That condition is recorded in [[Value iteration starts in the range of the value functions]]; the contraction and the uniqueness of the fixed points hold for any pair of value functions whatever the start.
- The bound $\gamma^k/(1-\gamma)$ is the worst case over initializations in the value range; the rate degrades as $\gamma\to 1$, which is why accelerated schemes for value iteration exist.
- A greedy policy with respect to a $Q$ within $\varepsilon$ of $Q^\star$ has value within $2\varepsilon/(1-\gamma)$ of $V^\star$ (Remark 4 of the source), which is what turns the value bound into a policy bound.