---
type: result
summary: "For a two-armed stochastic bandit with gap Δ, Thompson sampling has expected regret O(log T / Δ + 1 / Δ^3) after T rounds."
rigor: proved
kind: theorem
provenance: published
source: "[[agrawal2011analysis]]"
locator: "Theorem 1"
assumes: ["[[Stochastic multi-armed bandit (definition)]]", "[[Thompson sampling]]"]
independent-of: [target, architecture, initialization, objective, regime]
shows: []
quantity: ["[[Pseudo-regret of a bandit algorithm]]"]
uses: []
models: []
architectures: []
review: draft
---

Let a [[Stochastic multi-armed bandit (definition)]] have two arms with mean rewards $\mu_1>\mu_2$, and let $\Delta=\mu_1-\mu_2>0$. Run [[Thompson sampling]]. Then the expected regret after $T$ rounds, which equals the pseudo-regret $\overline{R}_T$ of [[Pseudo-regret of a bandit algorithm]], satisfies

$$\overline{R}_T = O\left(\frac{\log T}{\Delta}+\frac{1}{\Delta^3}\right).$$

```quote
From now on we will assume that the first arm is the unique optimal arm, i.e., $\mu^{*}=\mu_{1}>\arg\max_{i\neq 1}\mu_{i}$. Assuming that the first arm is an optimal arm is a matter of convenience for stating the results and for the analysis. The assumption of unique optimal arm is also without loss of generality, since adding more arms with $\mu_{i}=\mu^{*}$ can only decrease the expected regret; details of this argument are provided in Appendix A.

#### Theorem 1 .

For the two-armed stochastic bandit problem ($N=2$), Thompson Sampling algorithm has expected regret

$$\mathbb{E}[{\cal R}(T)]=O\left(\frac{\ln T}{\Delta}+\frac{1}{\Delta^{3}}\right)\vskip-7.22743pt$$

in time $T$, where $\Delta=\mu_{1}-\mu_{2}$.
```

## Proof

The source proves Theorem 1 in Section 3: it splits the rounds before the second arm has been played $24\log T/\Delta^2$ times from those after, and bounds the expected number of later plays of the second arm by a geometric waiting time controlled with Chernoff–Hoeffding bounds ([[agrawal2011analysis]], Sections 2 and 3). The proof is written for Bernoulli rewards; for rewards in $[0,1]$ the Bernoulli thinning of its Algorithm 2 gives Bernoulli observations with the same means and the same analysis applies ([[agrawal2011analysis]], Section 1.2).

## Remarks

- The source writes the expected regret as `\mathbb{E}[{\cal R}(T)]` and the horizon as `T`; this note writes the same quantity as the pseudo-regret $\overline{R}_T$, because the best mean $\mu^\star$ is fixed in the stochastic bandit and the source's formula $\sum_i \Delta_i \mathbb{E}[k_i(T)]$ is the definition of pseudo-regret ([[agrawal2011analysis]], Section 1.1).
- The source states the result with the first arm the unique optimal arm and notes that this is without loss of generality, since adding optimal arms can only decrease expected regret ([[agrawal2011analysis]], Section 1.3 and Appendix A).
- The source's Algorithm 1 is stated for Bernoulli rewards and its Algorithm 2 extends it to arbitrary distributions on $[0,1]$ ([[agrawal2011analysis]], Section 1.2); the entry on the algorithm is [[Thompson sampling]].
