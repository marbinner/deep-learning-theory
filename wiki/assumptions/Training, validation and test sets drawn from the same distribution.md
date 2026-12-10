---
type: assumption
summary: The training, validation and test sets are drawn from one distribution, so a calibrator fitted on the validation set is fitted for the distribution of the test set.
axis: data
source: "[[guo2017calibration]]"
locator: "Section 4"
review: draft
---

The training set, the validation set on which a post-processing method is fitted, and the test set on which its calibration is measured are drawn from the same distribution.

```quote
We assume that the training, validation, and test sets are drawn from the same distribution.
```

## Remarks

- The source states it for the calibration methods of Section 4: every method needs a hold-out validation set, which in practice can be the set used for tuning the hyperparameters, and the calibration is measured on a test set from the same distribution.
- It is a condition on the data alone, and it says nothing about the sizes of the three sets.
