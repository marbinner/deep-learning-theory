---
type: definition
kind: quantity
summary: The ambiguity of an ensemble is the weighted average squared deviation of the members' predictions from the ensemble prediction, a measure of how much they disagree.
source: "[[audhkhasi2013generalized]]"
locator: "Eq. (2)"
uses: ["[[Ensemble predictor]]"]
review: draft
---

Let $\bar f$ be the [[Ensemble predictor]] with members $f_1, \dots, f_M$ and weights $\alpha_1, \dots, \alpha_M$. The **ambiguity** of the ensemble at an input $x$ is the weighted average of the squared deviations of the members from the ensemble prediction,

$$a(x) = \sum_{j=1}^{M} \alpha_j \bigl( f_j(x) - \bar f(x) \bigr)^2 .$$

It is the variance of the members' predictions around their weighted mean, with the ensemble weights as the probabilities. It is zero when every member predicts the same value at $x$ and grows with their spread.

```quote
AD states that the squared error between the above $f(X)$ and $Y$ is
$\displaystyle[Y-f(X)]^{2}$
$\displaystyle=\sum_{k=1}^{K}w_{k}[Y-f_{k}(X)]^{2}-\sum_{k=1}^{K}w_{k}[f_{k}(X)-f(X)]^{2}\;.$
(2)
The first term on the right hand side is the weighted squared error of the individual experts with respect to $Y$. The second term quantifies the diversity of the ensemble and is the squared error spread of the experts around $f(X)$.
```

> [!notation]
> - $a(x)$ — the ambiguity of an ensemble at the input $x$.

## Remarks

- The ambiguity says how much the members disagree; it does not say whether the disagreement is useful. A set of members that are all wrong in different ways has a large ambiguity and a large average error, and the decomposition below subtracts the one from the other.
- The source writes the weights as `w_k` and the number of members as `K`; they are $\alpha_j$ and $M$ here.
- The definition is pointwise in $x$. Averaging it over the data distribution gives the expected ambiguity, which is the diversity term in the decomposition of the expected squared error.