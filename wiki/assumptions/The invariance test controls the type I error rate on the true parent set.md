---
type: assumption
summary: "The test of conditional independence between target and environment rejects the true causal parent set at significance level alpha with probability at most alpha."
axis: algorithm
source: "[[heinzedeml2018invariant]]"
locator: "Section 2.1, Equation (5)"
review: draft
---

Let $A^\star$ be the true causal parent set of the target and let the null hypothesis for a predictor subset $A$ be that the target is conditionally independent of the environment given the predictors in $A$. The test of this hypothesis rejects the null for the true parent set $A^\star$ at significance level $\alpha$ with probability at most $\alpha$.

```quote
If we can test (3) with the correct type I error rate in the sense that

$$P\big(H_{0,S^{*}}\mbox{ is rejected at level }\alpha\big)\leq\alpha,$$

(5)
```

> [!notation]
> - $A$ — a subset of predictor indices.
> - $A^\star$ — the true causal parent set of the target.
> - $\alpha$ — the significance level.

## Remarks

- The source states the condition as Equation (5) and uses it to derive the coverage guarantee of nonlinear invariant causal prediction, the unnumbered inequality immediately after Equation (5) showing that the probability that the estimate is contained in the true parent set is at least the probability that the true parent set is accepted, which is at least $1 - \alpha$.
- The source notes that in the general nonparametric case no nontrivial conditional independence test is known to have asymptotic level below the nominal significance level, which is why the paper evaluates several tests empirically (Section 1.4).
