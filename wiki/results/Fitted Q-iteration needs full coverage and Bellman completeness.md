---
type: result
summary: "For a finite discounted MDP with an i.i.d. batch, full concentratability and Bellman completeness of the value class give FQI a polynomial sample complexity."
rigor: proved
kind: theorem
provenance: published
source: "[[chen2019information]]"
locator: "Theorem 2"
assumes: ["[[Discounted Markov decision process]]", "[[Independent batch of transitions]]", "[[Full concentratability]]", "[[Bellman completeness]]", "[[Fitted Q-iteration]]"]
independent-of: [initialization, regime]
about: ["[[Coverage beyond observed actions]]"]
review: draft
---

Let a finite [[Discounted Markov decision process]] with discount factor $\gamma\in[0,1)$ have a batch $D$ of $n$ transitions satisfying [[Independent batch of transitions]] with data distribution $\mu$, and suppose $\mu$ satisfies [[Full concentratability]] with coefficient $C<\infty$. If a finite class $\mathcal{F}$ of action-value functions is closed under the Bellman optimality operator ([[Bellman completeness]] with $\mathcal{F}=\mathcal{G}$), then [[Fitted Q-iteration]] after $k$ iterations returns, with probability at least $1-\delta$ over the batch, a greedy policy $\hat g$ whose value satisfies

$$v^\star-v^{\hat g}\leq\varepsilon V_{\max}$$

when $k\to\infty$ and

$$n=O\!\left(\frac{C\log(\lvert\mathcal{F}\rvert/\delta)}{\varepsilon^2(1-\gamma)^4}\right).$$

```quote
#### Theorem 2 (Sample complexity of FQI).

Given a dataset $D=\{(s,a,r,s^{\prime})\}$ with sample size $|D|=n$ and $\mathcal{F}$ that satisfies completeness (Assumption 3 when $\mathcal{G}=\mathcal{F}$), w.p. $\geq 1-\delta$, the output policy of FQI after $k$ iterations, $\pi_{f_{k}}$, satisfies
$v^{\star}-v^{\pi_{f_{k}}}\leq\epsilon\cdot V_{\max}$ when $k\to\infty$
[...]
Only absolute constants are suppressed in Big-Oh notations. $\displaystyle n=O\left(\frac{C\ln\frac{|\mathcal{F}|}{\delta}}{\epsilon^{2}(1-\gamma)^{4}}\right).$
```

> [!notation]
> - $v^\star$ — the expected discounted return of an optimal policy from the initial state distribution.
> - $v^{\hat g}$ — the expected discounted return of the greedy policy `\hat g` returned by FQI.
> - $\hat g$ — the greedy policy of the final FQI iterate `f_k`.
> - $\varepsilon$ — the suboptimality tolerance, in `[0,1]`.
> - $\delta$ — the failure probability, in `(0,1)`.
> - $C$ — the concentratability coefficient of the data distribution `\mu`.
## Proof

The source proves the general finite-iteration and approximate-completeness bound in Appendix C, using a least-squares regression analysis with Bernstein's inequality and propagating the Bellman error through the iterates; the main text states the corollary above for exact completeness and infinite iteration (Section 3.2, with the proof sketch in Appendix D). It also notes that FQI may oscillate and need not have a fixed point, and the bound applies to the greedy policy of an iterate regardless of convergence.

## Remarks

- The finite-sample rate is $n^{-1/2}$ in suboptimality, linear in $C$ and logarithmic in the class size $|\mathcal{F}|$.
- [[Minimax Bellman-error regression]] attains the same rate when $\mathcal{F}$ satisfies [[Value-function realizability]] and an auxiliary class $\mathcal{G}$ satisfies [[Bellman completeness]], with $\log(\lvert\mathcal{F}\rvert\lvert\mathcal{G}\rvert/\delta)$ in place of $\log(\lvert\mathcal{F}\rvert/\delta)$ (Theorem 3 of the source).
- [[Without full coverage batch value-based learning has exponential sample complexity]] shows that the coverage condition cannot be dropped in general, even when realizability and completeness hold.