---
type: definition
kind: quantity
summary: The probability that a classifier gives a new example the wrong label, the fraction of misclassified instances.
source: "[[mignacco2020role]]"
locator: "Appendix A, Eq. (A.1)"
review: draft
---

The **classification error** of a classifier $\hat y$ on a task is the probability that it labels a new example drawn from the task's distribution wrongly,

$$\varepsilon=\mathbb{P}\bigl(\hat y(x)\neq y\bigr),$$

where the probability is over the draw of the example and of the training set the classifier was fitted on. For labels in $\{-1,1\}$ it is also the expected squared difference between the label and the prediction, divided by four, $\varepsilon=\tfrac14\,\mathbb{E}\bigl[(y-\hat y(x))^2\bigr]$.

> [!notation]
> - $\varepsilon$ — the classification error: the fraction of new examples that the classifier labels wrongly.

```quote
The generalization error is defined as the average fraction of mislabeled instances

$$\varepsilon_{\text{gen}}=\frac{1}{4}\mathbb{E}_{y_{\text{new}},{\bf x}_{\text{new}},{\bf X},{\bf y}}\left[\left(y_{\text{new}}-\hat{y}_{\text{new}}\right)^{2}\right],$$ (A.1)

where $y_{\text{new}}$ is the label of a new observation ${\bf x}_{\text{new}}$, and the estimator $\hat{y}_{\text{new}}$ is computed as
```

## Remarks

- The source calls the quantity the generalization error and measures it as the fraction of wrong labels (Eq. (A.1)). This note calls it the classification error, because the wiki uses *generalization error* for the gap between the training and the test performance as well.
- It is a property of the classifier and the distribution alone; it says nothing about the training error, which is the same fraction on the training sample.
