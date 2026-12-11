---
type: assumption
summary: The label space has three classes.
axis: target
source: "[[vaicenavicius2019evaluating]]"
locator: "Example 1, Section 2"
review: draft
---

The task is three-class classification: the label space is $\mathcal{Y} = \{1, 2, 3\}$.

```quote
Suppose $𝒴 = \{1, 2, 3\}$. Let $𝑔$ be a probabilistic classifier that predicts the six probability distributions in the first column of Table 1 with equal probability and assume that the true conditional distribution $ℙ[𝑌 ∈ ⋅ | 𝑔(𝑋)]$ is given by the second column.
```

## Remarks

- The source uses the example to show that confidence calibration does not imply calibration, a failure that needs at least three classes; for two classes the two conditions coincide.
- It is a condition on the target alone: it says nothing about the data, the classifier or how it was trained.
