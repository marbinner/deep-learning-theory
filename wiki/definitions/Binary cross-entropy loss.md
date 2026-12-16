---
type: definition
kind: object
summary: The loss for binary classification that is the negative log-likelihood of the observed binary label under the predicted probability.
axis: objective
source: "[[nokland2016direct]]"
locator: "Section 2, Eq. (4)"
review: draft
---

For a binary prediction $\hat y \in (0,1)$ and a binary label $y \in \{0,1\}$, the **binary cross-entropy loss** is

$$\ell(\hat y, y) = - y \log \hat y - (1-y)\log(1-\hat y).$$

```quote
where $f()$ is the non-linearity used in hidden layers and $f_{y}()$ the non-linearity used in the output layer. If we choose a logistic activation function in the output layer and a binary cross-entropy loss function, the loss for a mini-batch with size $N$ and the gradient at the output layer $e$ are calculated as

$$J=-\frac{1}{N}\sum_{m,n}y_{mn}\log\hat{y}_{mn}+(1-y_{mn})\log(1-\hat{y}_{mn})$$

(4)

$$e=\delta a_{y}=\frac{\partial J}{\partial a_{y}}=\hat{y}-y$$
```

## Remarks

The source writes the mini-batch average over output units by `m` and examples by `n`, and uses `\hat{y}` for the predicted probability after a logistic activation.
