---
type: definition
kind: object
family: loss
summary: "The mean squared error: the average, over the training examples, of the squared difference between the prediction and the target."
axis: objective
source: "[[zhou2022optimization]]"
locator: "Section 2, Eq. (2)"
task: classification
review: draft
---

The **mean squared error** is the [[Squared loss|squared loss]] of the difference between the prediction and the target, averaged over the $n$ training examples:

$$\hat R(\hat f) = \frac{1}{n} \sum_{i=1}^{n} \left\lVert \hat f(x_i) - y_i \right\rVert^2 ,$$

where $\hat f$ maps an input to a prediction $\hat f(x_i)$ and $y_i$ is the target of that example, both vectors with the same number of entries. The loss on one example is the squared Euclidean norm of its residual; the mean squared error is the empirical risk $\hat R$ of that loss, and the training objective $\mathcal{L}(\theta)$ is this average plus a penalty when there is one.

```quote
In this work, we focus on learning deep networks for multi-class classification tasks (say, with $K$ classes), where the class label of a sample $\bm{x}_{k,i}$ in the $k$-th class is given by a one-hot vector $\bm{y}_{k}\in\mathbb{R}^{K}$ with only the $k$th entry equal to unity ($1\leq k\leq K$). [...] To quantify this approximation, it can be done by optimizing a simple MSE loss as follows [...] where $\lambda>0$ is the regularization parameter (a.k.a., the weight decay parameter).
```

## Remarks

- The source writes the loss with a half in front of the mean over the `N=Kn` examples of its balanced classes, each class having `n` samples, and it adds a weight-decay term on all the parameters; this note writes the mean without the half over the `n` examples and leaves the penalty to $\mathcal{L}(\theta)$.
- The source states the loss for classification, with one-hot targets and balanced classes (Section 2). The same average of squared differences is used with real-valued targets, which is the setting of [[Squared loss]]; the source states no result for it.
- `proper-scoring-rule` is left empty: the source states no such property of this loss, and a scoring rule is a rule for a predictive distribution, which the source does not take as its object.
- A variant rescales the loss, weighting the correct class by a factor larger than one and scaling the target by a constant, for training with many classes (Section 2.2, Eq. (4)); that variant is not this entry.