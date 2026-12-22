---
type: assumption
summary: "For every label the loss is twice continuously differentiable in the prediction, and both derivatives are bounded by one constant."
axis: objective
source: "[[montanari2026phase]]"
locator: "Assumption 1(e), Remark 2.1"
review: draft
---

The loss on one example is a twice continuously differentiable function of the prediction for each label, and it is zero when the prediction equals the label. Its first and second derivatives in the prediction are bounded by a constant that does not depend on the label.

```quote
We note that the assumptions $\|\ell^{\prime}\|_{\infty}\leqslant C$ and $\|\ell^{\prime\prime}\|_{\infty}\leqslant C$ can be relaxed to polynomial growth conditions
```

## Remarks

- A smoothed Huber loss meets the condition. The squared loss does not, but the source allows it when the labels and the activation are bounded (Section 2.1).
