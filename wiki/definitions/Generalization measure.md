---
type: definition
kind: quantity
aliases: [Complexity measure]
summary: A quantity computed from a trained model, and possibly from the data and the optimizer, that is used to predict the generalization gap without access to held-out data.
source: "[[jiang2020fantastic]]"
locator: "Section 1"
review: draft
---

A **generalization measure**, also called a **complexity measure**, is a quantity $\mu$ computed from a trained model — and possibly from the training data and the optimizer — that is meant to grow with the [[Generalization gap (definition)|generalization gap]], so that a lower value of $\mu$ predicts a smaller gap. It may not be computed from a held-out set, since then it would be a measurement of the quantity it is meant to predict.

```quote
A core component in (theoretical or empirical) analysis of generalization is the notion of complexity measure; a quantity that monotonically relates to some aspect of generalization. [...] A complexity measure may depend on the properties of the trained model, optimizer, and possibly training data, but should not have access to a validation set.
```

> [!notation]
> - $\mu$ — a generalization measure: a quantity computed from a trained model that is used to predict the generalization gap.

## Remarks

- The definition says what a measure is for, not that any measure achieves it. Whether a proposed $\mu$ tracks the gap in trained networks is an empirical question, and the subject of [[Empirical evaluation of generalization measures]].
- The two main sources of that article name the quantity differently: [[jiang2020fantastic]] writes `complexity measure` and [[dziugaite2020search]] writes `generalization measure` for the same role. This note uses the second name and keeps the first as an alias.
- A measure that is a generalization bound carries a further claim, that the gap is at most its value; a measure that is only observed to correlate with the gap carries no such claim. The studies that evaluate measures compare their rankings with the gap, not the numerical value of a bound, so they are about measures in the second, weaker sense.