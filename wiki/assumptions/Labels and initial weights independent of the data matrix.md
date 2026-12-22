---
type: assumption
summary: "The labels, one for each example, and the initial weights are independent draws that do not depend on the data matrix."
axis: [target, initialization]
source: "[[bosch2026frozen]]"
locator: "Sections 7.1 and 11.2, Theorem 7.5"
review: draft
---

The labels are independent draws from one law, the initial weights are independent draws from another, and both are independent of the data matrix. Labels with a linear teacher, $y = Xw^\star + \varepsilon$, can be brought to this form by training the difference of the weights and the teacher.

```quote
Let $\ell(\cdot;y)$ and $r$ be $C^{4}$ with bounded second, third and fourth derivatives (no convexity), $M$ and $\eta$ fixed, and let the row inputs $(y_{i})$, $(w_{0,j})$ be i.i.d. Gaussian.
```

> [!notation]
> - $w^\star$ — the weights of a linear teacher.
> - $\varepsilon$ — the label noise.

## Remarks

- The source calls these quantities row inputs. The Gaussian law is used for one bound on a variance, and the other conclusions need finite moments only (Theorem 7.5).
- Labels that depend on the data matrix through a non-linear function are not covered (Section 11.2). This leaves out logistic teachers, phase retrieval and other single-index targets.
