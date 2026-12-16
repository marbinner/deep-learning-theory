---
type: assumption
summary: "The environment variables are neither descendants nor parents of the target in the causal DAG of the target, predictors and environment."
axis: data
source: "[[heinzedeml2018invariant]]"
locator: "Definition 1"
review: draft
---

The environment variables $E$ are neither descendants nor parents of the target $y$ in the causal directed acyclic graph of the target, the predictors and the environment. The source calls such variables environmental variables.

```quote
We know or assume that the variables $E$ are neither descendants nor
parents of $Y$ in the causal DAG of $(Y,X,E)$.
If this is the case, we call $E$ environmental variables.
```

> [!notation]
> - $E$ — the environment variable.

## Remarks

- The source writes the target as `Y` and the predictors as `X`; this note writes $y$ for the target.
- The definition excludes a direct causal effect of the environment on the target, which is the assumption under which the true causal parents render the target independent of the environment.
