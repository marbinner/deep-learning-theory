---
type: assumption
summary: The training set is effectively infinite, so that the loss is limited by the model and not by the number of examples.
axis: regime
source: "[[sharma2020neural]]"
locator: "Abstract, Section 3.1 and Section 5"
implies: ["[[More samples than parameters]]"]
review: draft
---

The training data are supplied online, or the training set is large enough, that the number of training examples does not limit the loss. In this underfitting regime the loss that falls as a power law is the one in the number of parameters, and the scaling exponent is a property of the model and the data rather than of the sample size.

```quote
For each value of $k$, we train fully connected student networks of various widths and depths to imitate the outputs of the teacher. We work in the online setting, generating random inputs in $[-\frac{1}{2},\frac{1}{2}]^{k}$ so the dataset size is effectively infinite.
```

## Remarks

- The source states the condition for its teacher-student experiments, where fresh inputs are generated at every step. The same regime is what its prediction for trained networks assumes when it writes in the abstract that data is plentiful (abstract; Section 5).
- This implies [[More samples than parameters]], which says only that the sample is larger than the parameter count; here the sample is not the limiting size at all.
- The regime in which the two sizes are comparable is [[Proportional asymptotics]].
