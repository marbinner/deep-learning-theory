---
type: assumption
summary: The group removal experiment fits logistic or softmax regression with an intercept and penalizes the weights only.
axis: algorithm
assumes: ["[[Linear predictor]]", "[[Logistic loss]]", "[[Cross-entropy loss]]"]
source: "[[koh2019accuracy]]"
locator: "Section 3 and Appendix A"
models: ["[[Generalized linear model]]"]
review: draft
---

Use the logistic regression fit in scikit-learn with an intercept and a penalty on the weights only. For more than two classes the fit uses softmax regression. Choose the penalty by five-fold cross-validation over ten values, then fit on the training set. Refit once per group after dropping its examples.

```quote
[...] trained a logistic regression model (or softmax for multiclass) [...]
```

## Remarks

For the chemical–disease relation data the selection criterion is the F1 score. For the other datasets it is accuracy.
