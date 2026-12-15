---
type: result
summary: "In tabular discounted MDPs with i.i.d. data, single-policy concentrability determines a minimax lower bound with an imitation-learning term and a sqrt(C*-1)-controlled term."
rigor: proved
kind: theorem
provenance: published
source: "[[rashidinejad2021bridging]]"
locator: "Theorem 7"
assumes: ["[[Discounted Markov decision process]]", "[[Independent batch of transitions]]", "[[Single-policy concentrability]]"]
independent-of: [architecture, initialization, objective, algorithm, regime]
about: ["[[Coverage beyond observed actions]]"]
review: draft
---

Let $\mathsf{MDP}(C^\star)$ be the family of finite [[Discounted Markov decision process|discounted Markov decision processes]] with discount factor $\gamma\geq1/2$, finite state space $\mathcal{S}$, finite action space $\mathcal{A}$, bounded reward and data distribution $\mu$ satisfying $d^\star(s,a)/\mu(s,a)\leq C^\star$ for all state-action pairs, where $d^\star$ is the discounted occupancy of a deterministic stationary optimal policy $g^\star$. For any estimator $\hat g$ that takes a batch of $n$ i.i.d. transitions ([[Independent batch of transitions]]),

$$\inf_{\hat g}\sup_{M\in\mathsf{MDP}(C^\star)}\mathbb{E}_D\bigl[J(g^\star_M)-J(\hat g)\bigr]\gtrsim\min\!\left(\frac{1}{1-\gamma},\frac{\lvert\mathcal{S}\rvert}{(1-\gamma)^2 n}+\sqrt{\frac{\lvert\mathcal{S}\rvert(C^\star-1)}{(1-\gamma)^3 n}}\right).$$

```quote
#### Theorem 7 (Information-theoretic limit, MDP) .

For any $C^{\star}\geq 1,\gamma\geq 0.5$, one has

$\displaystyle\inf_{\hat{\pi}}\sup_{(\rho,\mu,P,R)\in\mathsf{MDP}(C^{\star})}\E_{\mathcal{D}}[J(\pi^{\star})-J(\hat{\pi})]\gtrsim\min\left(\frac{1}{1-\gamma},\frac{S}{(1-\gamma)^{2}N}+\sqrt{\frac{S(C^{\star}-1)}{(1-\gamma)^{3}N}}\right).$
```

> [!notation]
> - $g^\star$ — an optimal deterministic stationary policy of an MDP
> - $J(g)$ — the expected discounted return of policy `g` from the initial distribution.
> - $\mathcal{S}$ — the finite state space.
> - $C^\star$ — the single-policy concentrability coefficient
> - $\gamma$ — the discount factor.
> - $\mathsf{MDP}$ — the family of MDPs in the minimax problem.
> - $M$ — an MDP in the family.

## Proof

The source proves the lower bound in Appendix C.6 by constructing pairs of MDPs with single-policy concentrability at most $C^\star$ whose value functions differ by the stated amount and applying Le Cam's method; the two terms correspond to estimation under essentially full coverage and to the cost of estimating the behavior under partial coverage.

## Remarks

- The first term $\lvert\mathcal{S}\rvert/((1-\gamma)^2 n)$ is the imitation-learning rate when the data cover the optimal policy well; the second term involves $C^\star-1$ rather than $C^\star$ and is the price of not knowing the optimal policy's action values everywhere.
- [[Tabular pessimism adapts to single-policy coverage]] gives the matching VI-LCB upper bound in the regimes $C^\star=1+O(\log n/n)$ and $C^\star=\Omega(1)$; the source notes they do not match in the intermediate regime.
- The lower bound is information-theoretic and holds for every algorithm, including value-based and model-based methods; it shows that some coverage condition on the optimal policy's occupancy is unavoidable for polynomial rates in this tabular setting.