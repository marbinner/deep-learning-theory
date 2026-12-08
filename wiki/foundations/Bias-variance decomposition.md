---
type: foundation
aliases: [Bias-variance trade-off, Bias-variance tradeoff]
summary: The expected squared test error split into the squared bias of a predictor, its variance over training samples, and the noise in the labels.
home: "[[Foundations]]"
prerequisites: ["[[Supervised learning setup]]"]
review: draft
---

> [!claim]
> The expected squared error of a predictor on new data is the sum of three parts: the squared bias of the predictor, its variance over the training samples, and the noise in the labels. The first two can move in opposite directions as model capacity changes, but in wide networks they can fall together.

**Bias-variance decomposition** is the identity that writes the expected squared test error of a learned predictor as a sum of three terms: the squared distance between its average prediction and the target (the squared *bias*), how much its prediction moves from one training sample to another (the *variance*), and the noise that no predictor can remove. It is the standard way to say what a model's error is made of. The classical bias-variance *trade-off* is a further claim about how the first two terms move with capacity: a model that is too small has a high bias, one that is too large has a high variance, and the best capacity balances the two. That reading fails for overparameterized networks, in which both terms can decrease as the width grows ([[neal2019modern]]). The identity itself does not fail, and [[adlam2020understanding]] show that it has to be refined, not abandoned, to explain double descent.

```widget
id: double-descent-least-squares
caption: The limiting [[out-of-sample prediction risk]] of the [[minimum-norm least squares estimator]] against the number of parameters per sample, split into its variance (the lower area) and its squared bias (the upper area). The two areas are the terms of [[Asymptotic risk of minimum-norm least squares with isotropic features]], with the noise variance set to one, so the vertical axis is in units of that variance; the line above them is their sum, the risk in the limit. The dots are the risk in a simulation with $n$ samples, averaged over several draws of the input matrix. Below the interpolation threshold the risk is all variance; above it the variance falls while the squared bias grows.
```

## Definition

Fix a distribution over inputs and labels and a learning algorithm. The predictor is a random function: it changes with the training sample, and possibly with the algorithm's own randomness. Its bias at an input is the gap between its average prediction over training samples and the target, and its variance is the spread of its predictions around that average. Both are averaged over the inputs, which gives one number each.

![[Bias and variance of a predictor]]

## In the linear model

The decomposition is an identity, so it holds in every model with squared loss. In [[Linear regression]] with [[isotropic features with independent entries]] and [[proportional asymptotics]], both terms can be computed exactly in the limit. When there are more parameters than samples, the estimator is the [[minimum-norm least squares estimator]].

![[Asymptotic risk of minimum-norm least squares with isotropic features]]

Below the interpolation threshold the estimator is unbiased and all of the risk is variance. Above it the estimator cannot recover the part of the signal that lies outside the row space of the training inputs, which is the squared bias, and the variance term $\sigma^2 / (\gamma - 1)$ falls as $\gamma$ grows. The figure at the top of the page shows both terms. This is the calculation behind the classical part of [[Double descent]].

## Facts used in this wiki

The decomposition is an identity for squared loss, and it is the reference point against which claims about model size are stated.

![[Bias-variance decomposition of the squared test error]]

The classical trade-off adds a claim about how the terms move with capacity: the bias falls as the model grows and the variance rises, so that the total has a minimum at an intermediate size. [[neal2019modern]] measure both terms in fully connected networks and find that they can fall together as the width grows.

![[Bias and variance both fall with width in overparameterized networks]]

The identity still holds; what fails is the assumption that the variance must rise. [[adlam2020understanding]] make the point sharply. In random feature regression they compute a finer decomposition of the variance, into terms for the training data, the initialization and their interaction, and show that the interaction terms diverge at the interpolation threshold even though the bias is non-increasing in the width. The total variance can therefore be non-monotone while the bias decreases monotonically, and a single variance number hides which source is responsible.

## Where it is used

- [[Double descent]] uses the decomposition as the classical baseline, and the linear-model calculation above as its first exact example.
- [[Overparameterization]] and [[Benign overfitting]] concern the regime in which the variance need not grow with the number of parameters.
- [[Kernel regression learning curves]] and the [[Random features model]] are settings in which the terms of the decomposition are computed exactly.
- [[Interpolation]] is the boundary at which the variance terms of the linear model diverge.
