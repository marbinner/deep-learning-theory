---
type: assumption
summary: "Training runs full-batch gradient descent with learning rate 0.001 on the cross-entropy loss."
axis: algorithm
source: "[[hermann2020what]]"
locator: "Section 4.3, Models"
review: draft
---

Training minimizes the cross-entropy loss by full-batch gradient descent with learning rate $0.001$.

```quote
Training was via a cross-entropy loss, by full batch gradient descent (lr $=0.001$).
```

> [!notation]
> - $\mathrm{lr}$ — the learning rate, written by the source as `lr`.

## Remarks

The source reports five runs per condition (Figure 6 caption); it does not report the number of epochs or an initialization for these models.
