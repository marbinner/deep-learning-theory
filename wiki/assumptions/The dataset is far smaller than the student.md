---
type: assumption
aliases: [Student much larger than its dataset, Dataset far smaller than the student]
summary: The student model has far more parameters than the dataset it is trained on, and the dataset is large.
axis: regime
source: "[[bahri2024explaining]]"
locator: "Section 2.3"
review: draft
---

The student model has far more parameters than the dataset it is trained on, and the dataset is large: $p \gg n \gg 1$, where $n$ is the number of training samples and $p$ the number of parameters of the student. The source writes this as `P\gg D\gg 1`.

```quote
Consider the double limit of an overparameterized model with large training set size, $P\gg D\gg 1$.
```

## Remarks

- The source uses this condition for the teacher-student experiments, in which a teacher deep network generates the training data and a student network learns from it: the student has far more parameters than the dataset, and the dataset is large. The teacher's own size is not part of the condition; what the condition says is the proportion of the two sizes of the student's problem, the parameter count against the dataset size.
- It is the regime in which the source tests its resolution-limited prediction for the dataset: the exponents of the loss in the model size and in the dataset size are measured as the two grow, and they match the prediction $4/d$ for the dimension $d$ of the inputs to the teacher (Section 3.1).
