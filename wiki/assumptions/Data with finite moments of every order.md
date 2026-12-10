---
type: assumption
summary: The inputs and the labels are independent draws from continuous distributions whose moments of every order are finite.
axis: [data, target]
source: "[[gurbuzbalaban2021heavy]]"
locator: "Assumptions (A1) and (A2)"
review: draft
---

The training pairs $(x_i, y_i)$ are independent draws from a distribution on $\mathbb{R}^{d} \times \mathbb{R}$, with $p = d$ for the raw inputs. The inputs have a continuous distribution supported on $\mathbb{R}^{d}$, and the labels have a continuous density supported on $\mathbb{R}$; every moment of the inputs and of the labels is finite. In particular every moment that the recursion needs exists, so a heavy tail of the iterates cannot come from a moment of the data that is infinite.

```quote
(A1) $a_{i}$’s are i.i.d. with a continuous distribution supported on $\mathbb{R}^{d}$ with all the moments finite. All the moments of $a_{i}$ are finite. [...] (A2) $y_{i}$ are i.i.d. with a continuous density whose support is $\mathbb{R}$ with all the moments finite.
```

## Remarks

- The source states the two halves as separate assumptions, (A1) for the inputs and (A2) for the labels, and says that both hold throughout the paper. They are written here as one condition because each result that cites it needs both, and both say the same thing of their part: a continuous distribution with all moments finite.
- The condition is satisfied when the inputs and the labels are Gaussian, which is the case the source analyses in most of its results.
- A distribution can have moments of every order and still be heavy-tailed, as a log-normal is; the condition rules out a heavy tail with infinite variance, not every heavy tail.
