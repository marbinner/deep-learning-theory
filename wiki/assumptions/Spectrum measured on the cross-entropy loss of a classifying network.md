---
type: assumption
summary: The loss is the empirical cross-entropy loss of a network with a fixed number of output classes and one-hot targets, averaged over a finite training set.
axis: objective
source: "[[papyan2018full]]"
locator: "Section 1"
review: draft
---

The loss is the empirical [[Cross-entropy loss|cross-entropy]] loss of a network whose output is the vector of scores of a classification problem with a fixed number $C$ of classes and one-hot targets, averaged over a finite training set.

```quote
Assume we are given $n$ training examples in $C$ classes, $\cup_{c=1}^{C}\{x_{i,c}\}_{i=1}^{n}$, and their corresponding one hot vectors $y_{c}$[...] Those are trained by minimizing the empirical cross-entropy loss $\ell$ on the training data, $\mathcal{L}(\theta)=\text{Ave}_{i,c}\{\ell(f(x_{i,c};\theta),y_{c})\}$[...] Here we denoted by $f(x_{i,c};\theta)\in\mathbb{R}^{C}$ the output of the classifier
```

## Remarks

- $C$ is what the outlier count is measured against in [[Number of Hessian outliers matches the number of classes on synthetic cluster data]] and in [[The Hessian spectrum of a deep network is a dense bulk plus a few isolated outliers]]. A statement about the Hessian of a regression loss, or of a network with one output, holds outside this assumption.
- The CIFAR-10 models of [[ghorbani2019investigation]] are trained with [[Label smoothing|label smoothing]] of 0.1, which keeps the loss bounded away from zero and so departs from the one-hot targets this assumption takes for granted; whether that run meets the assumption the paper does not say.
- The condition says nothing about the loss as a function of the parameters beyond the loss itself. [[The full Hessian, not a block of it or a Gauss-Newton approximation]] is a further condition on the objective.
- The two sources that train modern architectures add a weight decay of $5\times10^{-4}$ to the loss they measure ([[papyan2018full]], [[papyan2019measurements]]), so their statements do not meet [[No explicit regularization]]. The two sources on small networks state no such penalty, and none of the four states that its training set carries none.