---
type: definition
kind: property
summary: A feature model and its Gaussian surrogate have the same asymptotic training error and generalization error.
source: "[[hu2022universality]]"
locator: "Eqs. (3), (4) and (10)"
review: draft
---

A model that is linear in its feature vector and is fitted by minimizing a regularized empirical objective has a **training error**, the minimum value of that objective divided by the number of features, and a **generalization error**, the mean squared error, on a new sample drawn from the same distribution, between the label and a post-processing function of the fitted predictor. Two such models are **Gaussian equivalent** when, in a limit in which the number of samples, the input dimension and the number of features grow together with their ratios fixed, their training errors converge in probability to the same constant and their generalization errors converge in probability to the same constant.

The property is about the two limits and not about the two fitted predictors: it says that the numbers agree, and it does not say that the coefficients, the predictions or the feature vectors are close to one another.

```quote
The optimal weight vectors, the training and the generalization errors of these two formulations can then be written as $\boldsymbol{w}^{*}_{\boldsymbol{A}},\boldsymbol{w}^{*}_{\boldsymbol{B}}$, $\mathcal{E}_{\text{train}}(\boldsymbol{A}),\mathcal{E}_{\text{train}}(\boldsymbol{B})$, and $\mathcal{E}_{\text{gen}}(\boldsymbol{A}),\mathcal{E}_{\text{gen}}(\boldsymbol{B})$, respectively.
Roughly speaking, the Gaussian equivalence conjecture states that, under certain conditions on the feature matrix $\boldsymbol{F}$, we have
$$\mathcal{E}_{\text{train}}(\boldsymbol{A})\approx\mathcal{E}_{\text{train}}(\boldsymbol{B})\quad\text{and}\quad\mathcal{E}_{\text{gen}}(\boldsymbol{A})\approx\mathcal{E}_{\text{gen}}(\boldsymbol{B})\quad\text{as }p\to\infty.$$
(10)
```

## Remarks

- The property is stated for a pair of models, and the second is usually the [[Gaussian surrogate model]] of the first. It is a universality statement: the limit depends on the activation through its mean, its linear part and the size of what is left, and not on the rest of its distribution.
- The [[Gaussian design ansatz]] is a different form of the same idea, stated as an assumption about the eigenfunctions of a kernel rather than as a theorem about a feature map.
- The source states the property with the feature vectors of the two models compared, and proves it for the training error and for the generalization error separately.
