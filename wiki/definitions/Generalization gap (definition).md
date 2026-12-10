---
type: definition
kind: quantity
summary: The difference between the training error and the test error of a hypothesis, the quantity a generalization bound controls.
source: "[[zhang2017understanding]]"
locator: "Section 1"
review: draft
---

The **generalization gap** of a hypothesis $f$ is the difference between its test risk and its training risk,

$$\operatorname{gap}(f) = R(f) - \hat R(f) ,$$

where $R(f)$ is the risk: the expected loss of $f$ on a new example drawn from $\mathcal{D}$, and $\hat R(f)$ is the empirical risk: the average loss of $f$ on the training sample $S$.

```quote
Nonetheless, some of these models exhibit remarkably small generalization error, i.e., difference between "training error" and "test error".
```

> [!notation]
> - $\operatorname{gap}(f)$ — the generalization gap of the hypothesis $f$.

## Remarks

- The source calls the generalization error the difference between the training error and the test error; here the gap is written $R(f) - \hat R(f)$, the test risk minus the training risk, in the wiki's notation for the risk and the empirical risk.
- The PAC-Bayes bound of [[dziugaite2017computing]] bounds the expected test error of a distribution over hypotheses rather than of a single hypothesis; see [[PAC-Bayes bound controls the test error of a randomized classifier]].
