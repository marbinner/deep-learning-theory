---
type: assumption
summary: The label is a single-valued function of the input, so no input carries two different labels.
axis: [data, target]
source: "[[kolchinsky2019caveats]]"
locator: "Sections 1 and 2"
review: draft
---

The label is a deterministic function of the input on the distribution under consideration: $Y = f(A)$ for a single-valued function $f$, where $A$ is the input and $Y$ the label. The source states this for the empirical distribution of the training data, and notes that it may hold because the true label rule is deterministic or because each input occurs at most once in the training set. This is the case when every input belongs to one class, as in many classification problems.

```quote
In some scenarios, $Y$ may be a deterministic function of $X$, i.e., $Y=f(X)$ for some single-valued function $f$. For example, in many classification problems, it is assumed that any given input belongs to a single class, which implies a deterministic relationship between $X$ and $Y$.
```

> [!notation]
> - $A$ — the input random variable, with values in the input space $\mathcal{X}$.
> - $Y$ — the label random variable, with values in the label space $\mathcal{Y}$.

## Remarks

- The condition says that the label is a function of the input, not that the input distribution is discrete. It is the condition under which the information bottleneck curve becomes piecewise linear ([[The information bottleneck has trivial optima when the label is deterministic]]).
- It is stronger than [[No two instances with the same input carry different labels]]: that condition rules out one input with two labels on a sample, while this one fixes a single label for every possible input.
- A noisy true label rule that is not a point mass does not meet it when the condition is read on the true joint distribution; on the empirical training distribution it holds whenever each input occurs at most once, even for a noisy rule. [[Training has a fitting phase and a compression phase in the information plane]] is observed under such a noisy rule.