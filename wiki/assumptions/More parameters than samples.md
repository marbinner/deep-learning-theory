---
type: assumption
aliases: [Overparameterized regime, More features than samples]
summary: The model has more trainable parameters than there are training examples.
axis: regime
source: "[[tsigler2022benign]]"
locator: "Section 2"
review: draft
---

The number of trainable parameters exceeds the number of training examples, $p > n$. In [[Linear regression (definition)|linear regression]] the parameters are the coefficients, one for each feature, so the condition says that there are more features than samples.

```quote
Its goal is to learn an unknown real-valued function on $\mathbb{R}^{p}$ given noisy observations of its values in $n$ points. We operate in the overparameterized regime, i.e., $p>n$.
```

## Remarks

- Under this condition the training inputs of a linear model cannot have full column rank. When they have rank $n$, every vector of labels is fitted exactly by many coefficient vectors, and a result says which of them it means: the [[minimum-norm least squares estimator]] is one.
- The condition is on the two sizes alone and does not say by how much $p$ exceeds $n$. [[Proportional asymptotics]] lets both grow at a fixed ratio, which may be above or below one.
- [[muthukumar2020harmless]] state the condition for the number of features, which they write `d`. In [[bartlett2020benign]] it follows from the last assumption of their Definition 1, that the training inputs still span $n$ dimensions after any one eigendirection of the covariance is taken out.
- Why this regime helps is the subject of [[Overparameterization]].
