---
type: definition
kind: property
summary: The empirical risk converges to the population risk for every function in the class at once, so that the largest gap over the class tends to zero in probability.
source: "[[vonluxburg2008statistical]]"
locator: "Section 4.3, Uniform convergence"
review: draft
---

The [[Empirical risk|empirical risk]] **converges uniformly** over a [[Hypothesis class|hypothesis class]] $\mathcal{F}$ to the [[Population risk|population risk]] if, for every $\tau > 0$, the probability that the largest gap between the two over the class is at least $\tau$ tends to zero as the number of examples grows:

$$\mathbb{P}\left( \sup_{f \in \mathcal{F}} \lvert R(f) - \hat R(f) \rvert \ge \tau \right) \to 0 \qquad \text{as } n \to \infty.$$

```quote
The quantity on the right hand side is now what the uniform law of large numbers deals with. We say that the law of large numbers holds uniformly over a function class $\mathcal{F}$ if for all $\varepsilon>0$, $P(\sup_{f\in\mathcal{F}}|R(f)-\remp(f)|\geq\varepsilon)\to 0\text{ as }n\to\infty$.
```

> [!notation]
> - $\tau$ — the tolerance: a positive number.

## Remarks

- The source calls this the law of large numbers holding uniformly over a function class, and writes the empirical risk as `\remp(f)`; here it is $\hat R(f)$.
- The source writes the tolerance as `\varepsilon`; here it is $\tau$, because that letter is the accuracy in the definition of consistency.
- For a single function the law of large numbers already gives $\hat R(f) \to R(f)$ in probability. Uniform convergence asks for the same at every $f$ in the class at once. For an infinite class this need not follow from the convergence at each function, and the survey shows that the class of all functions is a case in which it fails.
- The property is a condition on the function class and the distribution, not on an algorithm. It is the condition that the [[Uniform convergence is necessary and sufficient for consistency of empirical risk minimization|Vapnik-Chervonenkis theorem]] shows to be equivalent to the consistency of empirical risk minimization.
- The definition says nothing about the rate at which the probability tends to zero. A bound at a finite $n$ is a stronger statement, and the survey gives such bounds in Section 5.
