---
type: result
summary: On CIFAR-10 and CIFAR-10.2, changing model hyperparameters, training duration or training-set size moves models along the same linear trend line rather than off it, with R² = 0.99 in each case.
rigor: empirical
provenance: published
source: "[[miller2021accuracy]]"
locator: "Section 3.2 and Figure 2"
assumes: ["[[CIFAR-10]]"]
shows: ["[[Accuracy on the line]]"]
about: ["[[Distribution shift]]"]
models: []
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, algorithm, regime]
review: draft
---

Classical and neural models were trained on [[CIFAR-10]] and evaluated on CIFAR-10.2 while systematically varying model hyperparameters (model size, regularization, optimization algorithm), training duration (every epoch's checkpoint) and training-set size (random subsets from 1% to 80% of the training set). In each case the models lie on the same linear trend line as the models of the base experiment, $R^2 = 0.99$: hyperparameter tuning, early stopping and changing the amount of i.i.d. training data move models along the trend line, but do not alter the linear fit. The same invariance holds for CINIC-10, the CIFAR-10-C fog shift, YCB-Objects and FMoW-WILDS (Appendix B of the source).

```quote
The linear trends we observe hold not just across different models, but also across variation in model and optimization hyperparameters, training dataset size, and training duration.
```

## Method

Both classical and neural models were trained on CIFAR-10 and CIFAR-10.2 while varying (1) model hyperparameters, (2) training duration and (3) training dataset size, and each model was evaluated on both test sets and plotted against the linear fit of the base experiment (Figure 2). The source reports $R^2 = 0.99$ for each of the three variations, and repeats the experiment for CINIC-10, CIFAR-10-C Fog, YCB-Objects and FMoW-WILDS in its Appendix B.

## Remarks

- The finding is what makes the trend a property of the shift rather than of a training recipe: a model selected by hyperparameter tuning, stopped early, or trained on a fraction of the data lands on the same line as the model it came from.
- The source draws a model-selection implication from the correlation property, not from this result: if the shifted distributions have the correlation property with respect to the training distribution, selecting the best model under these distribution shifts reduces to selecting the best model on the in-distribution test set (its Section 9.1).