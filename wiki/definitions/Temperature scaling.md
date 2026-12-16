---
type: definition
kind: procedure
axis: [algorithm]
aliases: [Temperature scaling (calibration)]
summary: A post-processing rule that divides the logits of a trained classifier by one scalar temperature fitted on a validation set, leaving the predicted class unchanged.
source: "[[guo2017calibration]]"
locator: "Section 4.2, Eq. (9)"
review: draft
---

Let a trained [[Calibration of a probabilistic classifier|probabilistic classifier]] on $C$ classes give, on an input $x$, a vector of logits $z(x) \in \mathbb{R}^C$, one for each class. **Temperature scaling** returns the distribution

$$q(x) = \operatorname{softmax}\bigl(z(x) / T\bigr),$$

with a single scalar parameter $T > 0$, the temperature, and predicts the class $\arg\max_k q(x)_k$. The temperature is chosen on a validation set by minimizing the negative log likelihood of the labels. At $T = 1$ the rule returns the original distribution, as $T \to \infty$ it approaches the uniform distribution $1/C$, and as $T \to 0$ it approaches a point mass on the most likely class.

```quote
Temperature scaling, the simplest extension of Platt scaling, uses a single scalar parameter $T>0$ for all classes. [...] Because the parameter $T$ does not change the maximum of the softmax function, the class prediction $\hat{y}_{i}^{\prime}$ remains unchanged. In other words, temperature scaling does not affect the model's accuracy.
```

```figure
id: temperature-scaling-probability
title: Class probabilities under temperature scaling against the temperature *T*
about: The softmax q(x) = softmax(z(x)/T) of Eq. (9), Section 4.2, of Guo, Pleiss, Sun and Weinberger, On Calibration of Modern Neural Networks (2017), for C classes whose logits have one largest entry and C − 1 equal smaller entries, the gap set by the control. The top class has probability 1/(1 + (C − 1) exp(−gap/T)) and each other class exp(−gap/T)/(1 + (C − 1) exp(−gap/T)). Drawn for T from 0.1 to 10 on a logarithmic axis, with C = 10 and gap = 2 by default; the grey line is the uniform limit 1/C and the vertical line is T = 1, the original distribution.
x: temperature *T* | 0.1 .. 10 | log
y: predicted probability | 0 .. 1
control: c | number of classes *C* | 2, 3, 10, 100 | 10
control: gap | top logit minus the others | 0.5 .. 5 step 0.5 | 2
let: r = exp(-gap/x)
series: top class | 1/(1+(c-1)*r)
series: each other class | r/(1+(c-1)*r)
series: uniform limit 1/*C* | 1/c | grey
rule: x = 1 | *T* = 1, the original distribution
```

> [!notation]
> - $T$ — the temperature, a positive scalar fitted on a validation set.
> - $z(x)$ — the vector of logits that the trained classifier gives to the input $x$.
> - $q(x)$ — the distribution over the classes that temperature scaling returns.
> - $\operatorname{softmax}$ — the softmax function, which maps a vector of scores to a distribution over the classes.

## Remarks

- The rule changes no parameter of the classifier; it is applied after training, and the source says it needs a hold-out validation set, which in practice can be the set used for tuning the hyperparameters.
- Because the temperature is one parameter for all classes, the rescaled distribution cannot change the order of the logits, and so the predicted class is unchanged: [[Temperature scaling leaves the predicted class unchanged]].
- The source compares it with histogram binning, isotonic regression, Bayesian binning into quantiles, and the vector and matrix variants of Platt scaling; it is the simplest of them and attains the lowest ECE on most vision rows of Table 1 (the table also has vision rows where histogram binning or vector scaling is lower), as in [[Temperature scaling lowers the expected calibration error on CIFAR-100]].
