---
type: result
summary: Uniform convergence of the empirical risk over a hypothesis class is necessary and sufficient for empirical risk minimization to be consistent over that class.
rigor: proved
kind: theorem
provenance: published
source: "[[vonluxburg2008statistical]]"
locator: "Theorem 3"
assumes: ["[[Supervised learning problem]]", "[[Hypothesis class]]", "[[Loss function]]", "[[Empirical risk minimization]]", "[[Sample size tending to infinity]]"]
independent-of: [initialization]
about: ["[[Supervised learning setup]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let the examples of a [[Supervised learning problem|supervised learning problem]] be drawn independently from $\mathcal{D}$, let $\mathcal{F}$ be a [[Hypothesis class|hypothesis class]], and let $\ell$ be a [[Loss function|loss function]]. Then [[Empirical risk minimization|empirical risk minimization]] over $\mathcal{F}$ is [[Consistency of a learning algorithm|consistent with respect to $\mathcal{F}$ and $\mathcal{D}$]] if and only if the [[Empirical risk|empirical risk]] converges [[Uniform convergence over a function class|uniformly over $\mathcal{F}$]] to the [[Population risk|population risk]]:

$$\mathbb{P}\left( \sup_{f \in \mathcal{F}} \lvert R(f) - \hat R(f) \rvert > \tau \right) \to 0 \quad \text{for all } \tau > 0 \quad \text{as } n \to \infty.$$

```quote
Theorem 3 (Vapnik & Chervonenkis) Uniform convergence [...] for all $\epsilon>0$, is a necessary and sufficient condition for consistency of empirical risk minimization with respect to $\mathcal{F}$.
```

## Proof

The source proves sufficiency in Section 4.3: for the empirical risk minimizer $f_n$, the excess risk over the best risk in the class is at most twice the largest gap over the class,

$$R(f_n) - \inf_{f \in \mathcal{F}} R(f) \le 2 \sup_{f \in \mathcal{F}} \lvert R(f) - \hat R(f) \rvert,$$

so uniform convergence gives consistency. For necessity the source refers to Vapnik and Chervonenkis (1971), Mendelson (2003) and Devroye et al. (1996) rather than repeating the argument.

## Remarks

- The source writes the tolerance as `\varepsilon`; here it is $\tau$.
- The source states the theorem for a general loss function and does not discuss whether a bounded loss is needed. It proves the sufficiency direction in Section 4.3 and cites the necessity direction to Vapnik and Chervonenkis (1971), Mendelson (2003) and Devroye et al. (1996) rather than proving it.
- The theorem identifies the property of the class that decides whether empirical risk minimization works in the limit. It does not say which classes have it; that is the subject of the capacity concepts of the survey's Section 5.
- The source gives an example in Section 4.2 in which a minimizer of the empirical risk over the class of all functions has risk one half while the best risk is zero, and shows in Section 5.4 that its bound (18) does not vanish for that class, so consistency cannot be concluded from it.
- Both properties are limits in the number of examples, which is why the statement names [[Sample size tending to infinity]]. The theorem says nothing about how fast the probability tends to zero at a finite sample size.
