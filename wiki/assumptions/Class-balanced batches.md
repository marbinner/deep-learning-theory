---
type: assumption
summary: Each training batch contains the same number of examples from every class; the proof of Theorem 3.4 also invokes a class-balanced dataset.
axis: data
source: "[[liu2026glitching]]"
locator: "Section 3.2, Theorem 3.4; Section 3.2, Theorem 3.7"
review: draft
---

In every batch on which the gradient is computed, each class contributes the same number of examples. The theorem states the condition on class-balanced batches; its proof of Theorem 3.4 also invokes a class-balanced dataset (Appendix C.1.5).

```quote
Consider a ReLU network with CE loss on class-balanced batches as in Theorem 3.4.
Under the geometric assumptions of Proposition 3.6, Softmax Collapse induces a positive feedback loop.
```

## Remarks

- The source assumes class-balanced batches in Theorem 3.4 and uses the same condition in Theorem 3.7. Its proof of Theorem 3.4 also invokes a class-balanced dataset (Appendix C.1.5).
