---
type: result
summary: "For Bernoulli rewards, any bandit strategy that plays each suboptimal arm o(T^a) times has liminf pseudo-regret / log T at least the sum of gap over Bernoulli KL divergence."
rigor: proved
kind: theorem
provenance: published
source: "[[bubeck2012regret]]"
locator: "Theorem 3.3"
assumes: ["[[Stochastic multi-armed bandit (definition)]]", "[[Bernoulli reward distributions]]", "[[Subpolynomial pulls of suboptimal arms]]", "[[Horizon tends to infinity]]"]
independent-of: [target, architecture, initialization, objective]
shows: []
quantity: ["[[Pseudo-regret of a bandit algorithm]]"]
uses: []
models: []
architectures: []
review: draft
---

Let a [[Stochastic multi-armed bandit (definition)]] have [[Bernoulli reward distributions]], and let a bandit algorithm satisfy [[Subpolynomial pulls of suboptimal arms]]. Then, as the [[Horizon tends to infinity|horizon tends to infinity]], the pseudo-regret after $T$ rounds satisfies

$$\liminf_{T\to\infty}\frac{\overline{R}_T}{\log T} \ge \sum_{i\,:\,\Delta_i>0}\frac{\Delta_i}{\operatorname{KL}(\mu_i,\mu^\star)},$$

where $\overline{R}_T$ and $\Delta_i$ are as in [[Pseudo-regret of a bandit algorithm]], and $\operatorname{KL}(\mu_i,\mu^\star)$ is the Kullback-Leibler divergence between the Bernoulli distributions with means $\mu_i$ and $\mu^\star$.

```quote
We now show that the result of the previous section is essentially unimprovable when the reward distributions are Bernoulli. For $p,q\in[0,1]$ we denote by $\mathrm{kl}(p,q)$ the Kullback-Leibler divergence between a Bernoulli of parameter $p$ and a Bernoulli of parameter $q$, defined as

$$\mathrm{kl}(p,q)=p\ln\frac{p}{q}+(1-p)\ln\frac{1-p}{1-q}~.$$

[...]

#### Theorem 3.3 (Distribution-dependent lower bound) .

Consider a strategy that satisfies $\mathbb{E}\,T_{i}(n)=o(n^{a})$ for any set of Bernoulli reward distributions, any arm $i$ with $\Delta_{i}>0$, and any $a>0$.
Then, for any set of Bernoulli reward distributions the following holds

$$\liminf_{n\to+\infty}\frac{\overline{R}_{n}}{\ln n}\geq\sum_{i\,:\,\Delta_{i}>0}\frac{\Delta_{i}}{\mathrm{kl}(\mu_{i},\mu^{*})}~.$$
```

## Proof

The source proves the theorem in Section 3 for two Bernoulli arms (it says "For simplicity, we only consider the case of two arms") by a change of measure between the bandit and a modified bandit in which the suboptimal arm is made slightly better; it attributes the result to Lai and Robbins (1985), who prove a more general statement ([[bubeck2012regret]], Section 3 and Section 4).

## Remarks

- The source writes the horizon as `n`, the number of arms as `K`, the Bernoulli divergence as `\mathrm{kl}` and the best mean as `\mu^{*}`; this note writes $T$, $N$, $\operatorname{KL}$ and $\mu^\star$.
- The theorem gives a lower bound on the pseudo-regret of any strategy satisfying [[Subpolynomial pulls of suboptimal arms]]; the survey notes that one cannot in general bound the expected regret against the realized best arm better than of order $\sqrt{T}$ ([[bubeck2012regret]], Chapter 2).
- The bound is a lower bound in the gap and the Kullback-Leibler divergence; the survey compares it with the α-UCB bound through two inequalities relating the Bernoulli Kullback-Leibler divergence to the squared gap and to the Bernoulli parameters ([[bubeck2012regret]], Eq. (12)).
