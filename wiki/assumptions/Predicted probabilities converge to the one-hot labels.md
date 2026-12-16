---
type: assumption
summary: On the training set the predicted probability vector of the model converges to the one-hot label of the true class.
axis: trajectory
source: "[[liu2026glitching]]"
locator: "Theorem A.1"
review: draft
---

After training has reached the interpolation regime, for each training example the predicted probability vector over the classes converges to the one-hot vector of the correct class. This is the sense in which the source's cross-entropy loss converges to zero along the run; it is stronger than merely predicting the correct class.

```quote
if the model converges to an interpolation solution (i.e., the predicted probability vector $\hat{y}$ converges to the one-hot label $y$)
```

## Remarks

- [[Interpolation of the training data]] states that the model fits every training example exactly, without saying that its predicted probabilities converge to the one-hot labels. The condition here is the one the source uses for the vanishing Hessian under cross-entropy loss.
