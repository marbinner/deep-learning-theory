---
type: assumption
summary: "The dimension grows without bound, so that a statement is about all sufficiently large dimensions and says nothing about any fixed one."
axis: regime
source: "[[montanari2014statistical]]"
locator: "Theorem 2"
review: draft
---

The dimension $d$ of the problem tends to infinity. A statement under this condition holds for every sufficiently large $d$, with constants that do not depend on $d$, and says nothing about a fixed dimension or about a rate of convergence.

```quote
we have for $n$ large enough, and all $s>0$ [...] with probability at least $1-2e^{-ns^{2}/(16k)}$
```

## Remarks

- The source writes the dimension `n`; this wiki writes it $d$. The passage is from the statement of Theorem 2, where the asymptotic regime of the model is fixed once for the results that follow.
- This is a condition on the `regime` alone: it fixes no distribution, no algorithm and no loss, and a result that names it can be about any estimator in the setting of its other conditions.
