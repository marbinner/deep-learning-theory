---
type: result
summary: In five classification experiments the rank correlations between group influence and retraining ranged from 0.89 to 0.99, even though the errors in individual estimates could be large.
rigor: empirical
provenance: published
source: "[[koh2019accuracy]]"
locator: "Section 3, Figure 1 and Appendix A"
assumes: ["[[Fitting linear classifiers for group deletion]]", "[[MNIST]]"]
unreported: [initialization]
quantity: ["[[Effect of removing a group of training examples]]"]
models: ["[[Generalized linear model]]"]
review: draft
---

For [[Fitting linear classifiers for group deletion|regularized logistic and softmax regression]], compare the [[Effect of removing a group of training examples|estimated effect of removing a group]] with the measured change after retraining. Across the plots in Figure 1 of [[koh2019accuracy]], the Spearman rank correlations range from 0.89 to 0.99. Individual estimates can still have large absolute and relative errors.

```quote
[...] highly correlated (Spearman $\rho$ of $0.89$ to $0.99$ across all plots) [...]
```

The comparisons cover Diabetes, Enron, Dogfish, [[MNIST]] and the chemical–disease relation dataset. The measurements are the test score, the test loss and the sum of the losses on the removed points. The multiclass MNIST comparison omits the scalar test score.

## Method

The authors construct groups ranging from 0.25 to 25 per cent of a training set. They use shared feature values, clusters of features or gradients, random draws within or across classes, and the two tails of the individual influence estimates. They refit once per group. The test examples shown in Figure 1 have the highest loss on their respective datasets.

## Remarks

A rank correlation asks whether one group tends to have a larger signed effect than another. Predicting the numerical change in a score is a separate task. The reported range describes the constructed groups in Figure 1. It gives no bound on a particular deletion or on a deep classifier.
