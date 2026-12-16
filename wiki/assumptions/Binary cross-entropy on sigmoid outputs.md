---
type: assumption
summary: The output unit is a logistic sigmoid and the training objective is binary cross-entropy averaged over the mini-batch.
axis: objective
source: "[[nokland2016direct]]"
locator: "Section 2, Eqs. (4)-(5)"
review: draft
---

The output unit applies a logistic sigmoid to its pre-activation, and the objective is the binary cross-entropy loss averaged over the mini-batch, so that the output error is $e = \hat y - y$.

> [!notation]
> - $e$ — the output error at the output layer.

```quote
where $f()$ is the non-linearity used in hidden layers and $f_{y}()$ the non-linearity used in the output layer. If we choose a logistic activation function in the output layer and a binary cross-entropy loss function, the loss for a mini-batch with size $N$ and the gradient at the output layer $e$ are calculated as

$$J=-\frac{1}{N}\sum_{m,n}y_{mn}\log\hat{y}_{mn}+(1-y_{mn})\log(1-\hat{y}_{mn})$$

(4)

$$e=\delta a_{y}=\frac{\partial J}{\partial a_{y}}=\hat{y}-y$$
```

## Remarks

The source writes the batch size as `N` and the output error as `e`. The definition of this loss is [[Binary cross-entropy loss]].
