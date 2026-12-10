---
type: definition
kind: property
summary: A generative model generalizes when its learned distribution does not depend on the particular training sample, so models trained on different samples learn nearly the same distribution.
source: "[[kadkhodaie2024generalization]]"
locator: "Section 2.1"
review: draft
---

A generative model **generalizes** when its learned distribution is nearly the same for every training sample drawn from the same data distribution: the model variance is near zero, and the model is not overfitted to the particular examples it saw. The source calls this an absence of overfitting and measures it by the difference between performance on the training and test sets and by the agreement of two models trained on disjoint subsets.

```quote
Here, we define generalization as near-zero model variance (i.e., an absence of overfitting), which is agnostic to model bias. This is the subject of Section 2.2.
```

## Remarks

- This is a definition of generalization as stability with respect to the training sample, not as a small distance to the true density. A model with high model bias can have near-zero model variance and still be far from the true distribution; the source measures model bias separately.
- Two models trained on disjoint subsets that generate nearly identical samples from the same noise are evidence of near-zero model variance in this sense.
