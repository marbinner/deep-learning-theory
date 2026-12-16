---
type: result
summary: "On a stochastic bandit with rewards in [0, 1], α-UCB with α > 2 has pseudo-regret at most a sum over suboptimal arms of 2α log T / Δ_i plus α/(α − 2)."
rigor: proved
kind: theorem
provenance: published
source: "[[bubeck2012regret]]"
locator: "Theorem 2.1 and Eq. (8)"
assumes: ["[[Stochastic multi-armed bandit (definition)]]", "[[Alpha-UCB algorithm]]"]
independent-of: [target, architecture, initialization, objective, regime]
shows: []
quantity: ["[[Pseudo-regret of a bandit algorithm]]"]
uses: []
models: []
architectures: []
review: draft
---

Let a [[Stochastic multi-armed bandit (definition)]] have rewards in $[0,1]$, and run the [[Alpha-UCB algorithm]] with parameter $\alpha>2$. Then the pseudo-regret after $T$ rounds, as defined in [[Pseudo-regret of a bandit algorithm]], satisfies

$$\overline{R}_T \le \sum_{i\,:\,\Delta_i>0}\left(\frac{2\alpha}{\Delta_i}\log T + \frac{\alpha}{\alpha-2}\right),$$

where the sum is over the arms $i$ with $\Delta_i>0$.

```quote
In case of $[0,1]$-valued random variables, taking $\psi(\lambda)=\tfrac{\lambda^{2}}{8}$ in (6) —the Hoeffding’s Lemma— gives $\psi^{*}(\varepsilon)=2\varepsilon^{2}$, which in turns gives the following pseudo-regret bound

$$\overline{R}_{n}\leq\sum_{i:\Delta_{i}>0}\left(\frac{2\alpha}{\Delta_{i}}\ln n+\frac{\alpha}{\alpha-2}\right)~.$$

(8)

In this important special case of bounded random variables we refer to $(\alpha,\psi)$-UCB simply as $\alpha$-UCB.
```

## Proof

The source proves Theorem 2.1 in Section 2.2: for each suboptimal arm, a union bound over the rounds and the confidence inequality (7) bound the expected number of its plays, and summing over the suboptimal arms gives the pseudo-regret bound. For rewards in $[0,1]$, Hoeffding's lemma gives the quadratic moment bound whose transform is twice the square of its argument, which turns the denominator into twice the square of half the gap and yields Eq. (8) ([[bubeck2012regret]], Section 2.2).

## Remarks

- The source writes the horizon as `n`, the number of arms as `K` and the logarithm as `\ln`; this note writes $T$, $N$ and $\log$.
- The theorem bounds the pseudo-regret, the regret against the best arm in expectation, and not the expected regret against the arm that is best on the realized rewards; the survey notes that the latter cannot in general be bounded better than of order $\sqrt{T}$ ([[bubeck2012regret]], Chapter 2).
- The survey states the general two-parameter UCB bound first and obtains this bounded-reward bound as its special case ([[bubeck2012regret]], Theorem 2.1 and Eq. (8)).
