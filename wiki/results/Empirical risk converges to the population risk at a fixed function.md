---
type: result
summary: For a fixed function and a loss in the unit interval, the empirical risk is within a given distance of the population risk with probability at least one minus two exponentials in the sample size.
rigor: proved
kind: theorem
provenance: published
source: "[[vonluxburg2008statistical]]"
locator: "Section 4.1, Eq. (8)"
assumes: ["[[Supervised learning problem]]", "[[Bounded loss on one example]]", "[[Function fixed before the sample is drawn]]"]
independent-of: [architecture, initialization, regime]
quantity: ["[[Generalization gap (definition)]]"]
about: ["[[Supervised learning setup]]"]
review: draft
---

Let the examples of a [[Supervised learning problem|supervised learning problem]] be drawn independently from $\mathcal{D}$, and let the [[Loss function|loss]] take values in $[0, 1]$. Then for every function $f$ fixed in advance and every $\tau > 0$,

$$\mathbb{P}\left( \lvert \hat R(f) - R(f) \rvert \ge \tau \right) \le 2\exp\left( -2n\tau^2 \right),$$

where $\hat R(f)$ is the [[Empirical risk|empirical risk]] on $n$ examples and $R(f)$ is the [[Population risk|population risk]]. Equivalently, with probability at least $1 - 2\exp(-2n\tau^2)$ the absolute value of the [[Generalization gap (definition)|generalization gap]] of $f$ is smaller than $\tau$.

> [!notation]
> - $\tau$ — the tolerance: a positive number.

```quote
Again, we can apply this theorem to the setting of empirical and true risk. This leads to a bound which states how likely it is that for a given function $f$ the empirical risk is close to the actual risk: [...] For any fixed function (and sufficiently large n), it is thus highly probable that the training error provides a good estimate of the test error.
```

## Proof

The source applies Hoeffding's inequality to the $n$ independent losses $\ell(f(x_i), y_i)$, which take values in $[0, 1]$ and have mean $R(f)$, and obtains the bound as Eq. (8). The Hoeffding inequality itself is Eq. (7) of Section 4.1.

## Remarks

- The source writes the tolerance as `\varepsilon`; here it is $\tau$.
- The loss is taken to lie in the unit interval, the case the source states. The assumption [[Bounded loss on one example]] allows a bound $C$; this statement is that assumption with $C = 1$. The 0--1 loss of binary classification, which takes the values 0 and 1, meets the condition.
- The function must be fixed before the sample is drawn. The source points out that the classifier returned by empirical risk minimization depends on the sample, so the bound does not apply to it, and that this is where empirical risk minimization can fail.
- The bound is a statement for each fixed sample size, with no limit taken, which is why this result lists the regime under `independent-of`.
- Nothing is assumed about the class $f$ comes from: it may be any function from any hypothesis class, and it need not be produced by an algorithm at all. What the bound requires is [[Function fixed before the sample is drawn|that $f$ be fixed before the sample is drawn]]; a function chosen from the training sample, as the function returned by empirical risk minimization is, is excluded.
- The result is about the [[Generalization gap (definition)|generalization gap]] of one function. A bound that holds for the function chosen from a class needs the gap to be small uniformly over the class, which is [[Uniform convergence over a function class|uniform convergence]].
