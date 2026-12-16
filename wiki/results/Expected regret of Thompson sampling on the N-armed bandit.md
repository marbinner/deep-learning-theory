---
type: result
summary: "For an N-armed stochastic bandit with gaps Δ_i, the expected regret of Thompson sampling after T rounds is at most O((sum_i 1 / Δ_i^2)^2 log T)."
rigor: proved
kind: theorem
provenance: published
source: "[[agrawal2011analysis]]"
locator: "Theorem 2"
assumes: ["[[Stochastic multi-armed bandit (definition)]]", "[[Thompson sampling]]"]
independent-of: [target, architecture, initialization, objective, regime]
shows: []
quantity: ["[[Pseudo-regret of a bandit algorithm]]"]
uses: []
models: []
architectures: []
review: draft
---

Let a [[Stochastic multi-armed bandit (definition)]] have $N$ arms, with arm $1$ the unique optimal arm and gaps $\Delta_i=\mu_1-\mu_i$ for $i=2,\dots,N$. Run [[Thompson sampling]]. Then the expected regret after $T$ rounds, which equals the pseudo-regret $\overline{R}_T$ of [[Pseudo-regret of a bandit algorithm]], satisfies

$$\overline{R}_T \le O\left(\left(\sum_{i=2}^N \frac{1}{\Delta_i^2}\right)^2 \log T\right).$$

```quote
From now on we will assume that the first arm is the unique optimal arm, i.e., $\mu^{*}=\mu_{1}>\arg\max_{i\neq 1}\mu_{i}$.

[...]

#### Theorem 2 .

For the $N$-armed stochastic bandit problem, Thompson Sampling algorithm has expected regret

$$\mathbb{E}[{\cal R}(T)]\leq O\left(\left(\sum_{a=2}^{N}\frac{1}{\Delta_{a}^{2}}\right)^{2}\ln T\right)\vskip-7.22743pt$$

in time $T$, where $\Delta_{i}=\mu_{1}-\mu_{i}$.
```

## Proof

The source proves Theorem 2 in Section 4 by separating the suboptimal arms that have been played at least $24\log T/\Delta_i^2$ times from those that have not, and bounding the plays of the first group between consecutive plays of the optimal arm through a geometric waiting time and the concentration of beta posteriors ([[agrawal2011analysis]], Section 4 and Appendix D). The Bernoulli analysis extends to $[0,1]$ rewards through the Bernoulli thinning of Algorithm 2 ([[agrawal2011analysis]], Section 1.2).

## Remarks

- The source sums over the index `a` from $2$ to $N$; this note uses the index $i$ throughout, as in [[Pseudo-regret of a bandit algorithm]].
- The source notes that the bound has the optimal dependence on $\log T$ but an inferior dependence on the gaps compared with UCB1: the exponent of the gaps is $4$ against $1$ ([[agrawal2011analysis]], Section 1.3).
- The source states the result for a unique optimal arm and notes that this is without loss of generality, since adding optimal arms can only decrease expected regret ([[agrawal2011analysis]], Appendix A).
