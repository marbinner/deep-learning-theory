---
type: result
summary: "For a finite discounted MDP with an i.i.d. batch, an information-theoretic model-based algorithm needs only model realizability and full concentratability."
rigor: proved
kind: corollary
provenance: published
source: "[[chen2019information]]"
locator: "Corollary 6"
assumes: ["[[Discounted Markov decision process]]", "[[Independent batch of transitions]]", "[[Full concentratability]]", "[[Model realizability]]", "[[Minimax Bellman-error regression]]"]
independent-of: [initialization, regime]
about: ["[[Coverage beyond observed actions]]"]
review: draft
---

Let a finite [[Discounted Markov decision process]] have a batch $D$ of $n$ transitions satisfying [[Independent batch of transitions]] with data distribution $\mu$, and suppose $\mu$ satisfies [[Full concentratability]] with coefficient $C<\infty$ and [[Model realizability]] holds with a model class $\mathcal{M}$ containing the true MDP $M$. Then the information-theoretic [[Minimax Bellman-error regression]] applied to the value class $\{Q^\star_{M'}:M'\in\mathcal{M}\}$ and the Bellman-backup class built from $\mathcal{M}$ returns an $\varepsilon V_{\max}$-optimal policy with probability at least $1-\delta$ whenever

$$n=O\!\left(\frac{C\log(\lvert\mathcal{M}\rvert/\delta)}{\varepsilon^2(1-\gamma)^4}\right).$$

```quote
#### Corollary 6 (Batch model-based RL only needs realizability) .

Let $D=\{(s,a,r,s^{\prime})\}$ be a dataset with sample size $|D|=n$, $C$ as defined in Assumption 1, and $\mathcal{M}$ a model class that realizes the true MDP $M$, i.e., $M\in\mathcal{M}$. There exists an (information-theoretic) algorithm that takes $\mathcal{M}$ as input and return an $(\epsilon V_{\max})$-optimal policy w.p. $\geq 1-\delta$, if
$\displaystyle n=O\left(\frac{C\ln\frac{|\mathcal{M}|}{\delta}}{\epsilon^{2}(1-\gamma)^{4}}\right).$
```

> [!notation]
> - $\mathcal{M}$ — the model class containing the true MDP `M`.
> - $M$ — the true MDP.
> - $Q^\star_{M'}$ — the optimal action-value function of a model `M'\in\mathcal{M}`.
> - $v^\star$ — the expected return of an optimal policy
> - $C$ — the concentratability coefficient of the data distribution `\mu`.
> - $\varepsilon$ — the suboptimality tolerance
## Proof

The source proves the corollary in Section 5.1 by setting $\mathcal{F}=\{Q^\star_{M'}:M'\in\mathcal{M}\}$ and $\mathcal{G}=\{\mathcal{T}_{M'}Q^\star_{M''}:M',M''\in\mathcal{M}\}$. These classes satisfy realizability and completeness, with $\log\lvert\mathcal{F}\rvert\leq\log\lvert\mathcal{M}\rvert$ and $\log\lvert\mathcal{G}\rvert\leq2\log\lvert\mathcal{M}\rvert$, so the bound of [[Fitted Q-iteration needs full coverage and Bellman completeness|Theorem 3]] applies to [[Minimax Bellman-error regression]].

## Remarks

- The source presents the result as showing that batch model-based reinforcement learning needs only realizability of the model class as a representation condition, because the value classes built from the model class obtain Bellman completeness for free (Section 5.1).
- The algorithm is information-theoretic: it takes the model class as input and uses the minimax optimization, not a practical model-fitting procedure.
- The result still requires [[Full concentratability]]; it shows that the representation condition for model-based learning can be weaker than for value-based learning, not that coverage can be avoided.