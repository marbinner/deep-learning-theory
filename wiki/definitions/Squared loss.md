---
type: definition
kind: object
aliases: [Square loss, Squared error loss]
summary: The loss on one example that is the square of the difference between the prediction and the label.
axis: objective
review: draft
---

The **squared loss** of a prediction $\hat y$ for a label $y$ is

$$\ell(\hat y, y) = (\hat y - y)^2 ,$$

and the training objective is its average, or its sum, over the training examples.

## Remarks

- Papers differ by constant factors: a half in front of the square, or the sum in place of the average. The minimizers are the same. The learning rate at which gradient descent takes the same steps differs by that factor.
- For a model that is linear in its parameters this is least squares, as in [[Linear regression (definition)|linear regression]].
