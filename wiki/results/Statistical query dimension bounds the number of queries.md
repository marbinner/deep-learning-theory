---
type: result
summary: "A concept class whose statistical query dimension is s needs at least (s times the squared tolerance minus one) over two queries, which rules out efficient statistical query learning of a class with an exponentially large dimension."
rigor: proved
kind: theorem
provenance: published
source: "[[reyzin2020statistical]]"
locator: "Theorem 12"
assumes: ["[[Statistical query oracle]]"]
quantity: ["[[Statistical query dimension]]"]
about: ["[[Statistical query framework]]"]
independent-of: [data, target, architecture, initialization, objective, regime]
review: draft
---

Let the concept class have [[Statistical query dimension|statistical query dimension]] $s$ under the distribution $\mathcal{D}$. Then every learner that has only the [[Statistical query oracle]] and learns the class under $\mathcal{D}$ to accuracy at least $\tau$, using only tolerances of at least $\tau > 0$, makes at least

$$ \frac{s\tau^2 - 1}{2} $$

queries. At the tolerance $\tau = s^{-1/3}$ this is at least $(s^{1/3} - 1)/2$ queries.

```quote
Let $C$ be a concept class and let $d=\mathrm{SQ\mbox{-}DIM}_{D}(C)$. Then any SQ learning
algorithm that uses a tolerance parameter lower bounded by $\tau>0$ must make
at least $(d\tau^{2}-1)/2$ queries to learn $C$ with accuracy at least $\tau$.
In particular, when $\tau=1/d^{1/3}$, this means $(d^{1/3}-1)/2$ queries are needed.
```

## Proof

The source attributes the theorem to Blum, Furst, Jackson, Kearns, Mansour and Rudich (1994) and does not reproduce their proof. It gives instead a shorter argument of Szörényi (2009) for the weaker case of correlational queries (Section 3.1.1): if $s$ functions realize the statistical query dimension, then a query correlates with at least $\tau$ in absolute value with at most $2s/(s\tau^2 - 1)$ of them, by the Cauchy–Schwarz inequality and the bound on the pairwise correlations. An answer of zero therefore rules out at most that many functions, and eliminating all of them takes at least $(s\tau^2 - 1)/2$ queries.

## Remarks

- The theorem bounds the number of queries, not the time to compute them. The source's definition of efficient learning also requires the queries to be evaluable in time polynomial in the reciprocal of the accuracy and in the input size, and bounds the number of calls and the smallest tolerance in the same way (Definition 4).
- The source states the theorem for the learners of that definition, whose queries are the functions into $\{-1, 1\}$ of Definition 2, which is the model of [[Statistical query oracle]]. The wiki's [[Statistical query algorithm (definition)]] allows any bounded function of an example as a query, which is a larger class of algorithms; the source does not state this bound for it.
- The source writes the dimension as `d`; this note writes $s$, because $d$ is the input dimension.
- The bound grows with the tolerance: an oracle that answers less accurately, in the sense of a larger $\tau$, forces more queries. At $\tau = s^{-1/3}$ the bound is a cube root of the dimension, which is what makes a class with an exponentially large dimension need exponentially many queries; [[Sparse parity needs exponentially many statistical queries]] is such a bound for one class.
- The theorem is about one distribution. The source also defines the dimension as the maximum over the distributions of a class, and the bound then holds for every distribution.
- The source proves a weaker statement than the theorem for correlational queries, where the query is only correlated with the target; the bound against the full oracle is the one stated here, and the source cites the original proof for it.