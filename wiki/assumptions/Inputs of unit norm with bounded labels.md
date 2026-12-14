---
type: assumption
summary: Every training input has unit Euclidean norm and every label has absolute value at most one.
axis: data
source: "[[heckel2020early]]"
locator: "Section 3, Data model"
review: draft
---

The training examples $(x_i, y_i)$, $i = 1, \dots, n$, are drawn independently from a joint distribution on inputs and labels with

$$\lVert x_i \rVert_2 = 1 \qquad \text{and} \qquad |y_i| \le 1 ,$$

so no input is large and no label is extreme. The joint distribution is otherwise unrestricted.

```quote
We assume that we are given a training set $\mathcal{D}=\{(\mathbf{x}_{1},y_{1}),\ldots,(\mathbf{x}_{n},y_{n})\}$ with examples $(\mathbf{x}_{i},y_{i})$ drawn iid from some joint distribution. For convenience, we assume the datapoints are normalized, i.e., ${\left\|\mathbf{x}_{i}\right\|}_{2}=1$, and that the labels are bounded, i.e., $|y_{i}|\leq 1$.
```

## Remarks

- The condition bounds the scale of the data alone; it says nothing about how the labels depend on the inputs.
- The source gives no reason for the normalization beyond convenience; the kernels of Theorem 2 are functions of the inner product of two unit-norm inputs, which is why the norm is fixed at one.