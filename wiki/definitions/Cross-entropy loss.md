---
type: definition
kind: object
summary: The loss for classification that is the negative logarithm of the probability which the softmax of the model's scores gives to the correct class.
axis: objective
review: draft
---

For a classification task with $C$ classes, let the model give a vector of scores $\hat y = f(x; \theta) \in \mathbb{R}^C$, one for each class. The **cross-entropy loss** on an example with label $y \in \{1, \dots, C\}$ is the negative logarithm of the probability that the softmax of the scores gives to the label:

$$\ell(\hat y, y) = -\log \frac{\exp(\hat y_y)}{\sum_{k=1}^{C} \exp(\hat y_k)} .$$

> [!notation]
> - $C$ — the number of classes.
> - $\hat y$ — the vector of scores that the model gives to an input; $\hat y_k$ is the score of class $k$.

## Remarks

The loss is positive for every finite vector of scores. It tends to zero only as the score of the correct class exceeds every other score by an amount that grows without bound.
