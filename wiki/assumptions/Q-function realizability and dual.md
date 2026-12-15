---
type: assumption
summary: "The optimal action-value function and its Lagrange multiplier both belong to their respective bounded function classes."
axis: architecture
source: "[[uehara2023offline]]"
locator: "Assumptions 5 and 6"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

For a [[Discounted Markov decision process]] with behavior policy $\beta$, let $q^\star$ be the optimal action-value function and $l^\star$ its Lagrange multiplier. **Q-function realizability and dual** holds when $q^\star\in\mathcal{Q}$, the dual function $l^\star\in\mathcal{Z}$, the density-ratio coefficient $\lVert \nu_{g^\star,P_b}/P_b\rVert_\infty$ is finite, where $\nu_{g^\star,P_b}$ is the discounted occupancy of the optimal policy when the initial state is drawn from the state marginal of $P_b$, and every $Q\in\mathcal{Q}$ and $z\in\mathcal{Z}$ is bounded by $U_{\mathcal{Q}}$ and $U_{\mathcal{Z}}$ respectively.

```quote
#### Assumption 5 (Realizability of $Q^{\star}$-functions) .

Suppose $q^{\star}\in\mathcal{Q}$ and $\|q\|_{\infty}\leq B_{\mathcal{Q}}\,\forall q\in\mathcal{Q}$.

Next, we define the Lagrange multiplier:

$\displaystyle\textstyle\{P^{\star}\}^{\top}$
$\displaystyle:\mathcal{H}\ni f\mapsto\int P(\cdot\mid s,a)\pi^{\star}(\cdot\mid\cdot)f(s,a)\mathrm{d}\mu(s,a)\in\mathcal{H},$

$\displaystyle l^{\star}$
$\displaystyle\coloneqq\{(I-\gamma\{P^{\star}\}^{\top})^{-1}(q^{\star}P_{\pi_{b}})\}/P_{\pi_{b}}.$

While $l^{\star}$ involves the density ratio, this is always well-defined as long as $\|d_{\pi^{\star},{P_{b}}}/P_{b}\|_{\infty}<\infty$. Then, it can be similarly established that $(q^{\star},l^{\star})$ is a saddle point of $L_{0}(q,l)$ over $q\in\mathcal{H},l\in\mathcal{H}$ as we show in Lemma 2. We lastly require its realizability.

#### Assumption 6 (Realizability of Lagrange multiplier) .

Suppose $\|d_{\pi^{\star},{P_{b}}}/P_{b}\|_{\infty}<\infty$ and $l^{\star}\in\mathcal{L}$. Further suppose $\|l\|_{\infty}\leq B_{\mathcal{L}}\,\forall l\in\mathcal{L}$.
```

> [!notation]
> - $q^\star$ — the optimal action-value function of the MDP.
> - $l^\star$ — its Lagrange multiplier (dual function).
> - $Q$ — a candidate action-value function in the class Q.
> - $\mathcal{Q}$ — the class of candidate action-value functions.
> - $U_{\mathcal{Q}}$ — the bound on `\lvert Q\rvert` for `Q\in\mathcal{Q}`
> - $\beta$ — the behavior policy that collected the batch.
> - $g^\star$ — the optimal policy
> - $\mathcal{Z}$ — the class of dual functions.
> - $z$ — a candidate dual function in the class Z.
> - $\nu_{g^\star,P_b}$ — the discounted occupancy of the optimal policy when the initial state is drawn from the state marginal of the batch distribution.
> - $P_b$ — the batch distribution over state-action pairs.

## Remarks

- The source writes the policy as `\pi` and the dual function as `l`; this note writes them $g$ and $z$, because $\pi$ is the circle constant and $\ell$ the loss on one example.
- The source proves that $(q^\star,l^\star)$ is a saddle point of the population Lagrangian $L_0$ over the ambient space, and that restricting to $\mathcal{Q}$ and $\mathcal{Z}$ preserves the saddle point; realizability of both functions is what avoids Bellman completeness.
- The finite density-ratio coefficient is included in the condition because the source defines the dual function only when it is finite (Assumption 6).