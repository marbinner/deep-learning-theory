---
type: result
summary: The coefficient of not fitting a singleton is at least a constant times the weight the marginal frequency distribution puts on frequencies of order one over the sample size.
rigor: proved
kind: lemma
provenance: published
source: "[[feldman2020does]]"
locator: "Lemmas 2.6 and 2.7"
about: ["[[Memorization and the long tail]]", "[[Long-tailed mixture model]]"]
uses: ["[[Label memorization (definition)]]"]
assumes: ["[[Point frequencies drawn independently from a prior]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
uses: ["[[Label memorization (definition)]]"]
review: draft
---

Let the setting of [[Point frequencies drawn independently from a prior]] hold, with marginal frequency distribution $\bar\rho^N$ of a single point. Then for sufficiently large $n$ and $N$, the cost coefficient $\tau_1$ of multiplicity $1$ satisfies

$$\tau_1 \ge \frac{1}{5n}\,\mathtt{weight}\bigl(\bar\rho^N, [1/(3n), 2/n]\bigr),$$

and if in addition the largest frequency in the prior list is at most $1/200$, then

$$\tau_1 \ge \frac{1}{7n}\,\mathtt{weight}\bigl(\rho, [1/(2n), 1/n]\bigr).$$

Conversely, if no frequency of $\bar\rho^N$ lies in the interval $[v, u/n]$ for some $v \le 1/(2n)$, where $u = \log(1/(v \beta)) + 2$ and $\beta$ is the weight $\bar\rho^N$ puts below $v$, then

$$\tau_1 \le 2v.$$

The cost of not fitting a singleton is therefore set by the weight the frequency prior puts on frequencies of the order of $1/n$: a long-tailed prior with weight on those frequencies forces memorization, and a prior without them does not.

```quote
#### Lemma 2.6 .

For every frequency prior $\pi$ and sufficiently large $n,N$,

$$\tau_{1}\geq\frac{1}{5n}\cdot\mathtt{weight}\left(\bar{\pi}^{N},\left[\frac{1}{3n},\frac{2}{n}\right]\right).$$

If, in addition, $\pi_{\max}\leq 1/200$, then

$$\tau_{1}\geq\frac{1}{7n}\cdot\mathtt{weight}\left(\pi,\left[\frac{1}{2n},\frac{1}{n}\right]\right).$$

[...]

#### Lemma 2.7 .

Let $\pi$ be a frequency prior such that for some $\theta\leq\frac{1}{2n}$,
$\mathtt{weight}\left(\bar{\pi}^{N},\left[\theta,\frac{t}{n}\right]\right)=0$, where $t=\ln(1/(\theta\beta))+2$ for $\beta:=\mathtt{weight}\left(\bar{\pi}^{N},[0,\theta]\right)$.
Then $\tau_{1}\leq 2\theta$.
```

> [!notation]
> - $\mathtt{weight}$ — the weight a distribution puts on an interval: the probability mass it assigns to the frequencies in that interval.
> - $v$ — the frequency threshold of Lemma 2.7 of the source: the largest frequency below which the marginal distribution puts no weight in the interval $[v, u/n]$; the source writes it `$\theta$`.
> - $u$ — the upper end of the empty interval, in units of $1/n$; the source writes it `$t$`.
> - $\beta$ — the weight the marginal frequency distribution puts on frequencies below the threshold $v$.
> - $\tau_1$ — the cost coefficient of multiplicity $1$, from [[Not fitting a training example costs excess error on long-tailed data]].
> - $\bar\rho^N$, $\rho$ — as in [[Point frequencies drawn independently from a prior]].

## Remarks

- Lemma 2.6 of the source gives the lower bound and Lemma 2.7 the upper bound; this note states both, because together they say what the source says: the cost of not fitting a singleton is set by the weight of the prior on frequencies of the order of $1/n$.
- The constants $1/5$, $1/7$ and the factor $2$ are not optimized; the source states that it does not optimize the constants, its goal being the shape of the bound.
- The upper bound of Lemma 2.7 is the complement of the lower bound: when the prior has no weight on frequencies of the order of $1/n$, the coefficient $\tau_1$ is small, and not fitting a singleton is cheap. This is the case the source contrasts with the long-tailed one (Section 2.3).
