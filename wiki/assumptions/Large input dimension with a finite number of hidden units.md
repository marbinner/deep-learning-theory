---
type: assumption
summary: The input dimension grows while the number of hidden units of the network stays finite.
axis: regime
source: "[[goldt2020dynamics]]"
locator: "Introduction"
models: ["[[Two-layer network]]"]
review: draft
---

The input dimension $N$ goes to infinity while the number of hidden units of the network stays fixed and finite. The widths do not grow with the dimension, so the number of hidden units may be far smaller than the dimension, and the limit is not the infinite-width limit.

```quote
In this work we consider two-layer networks with a large input layer and a finite, but arbitrary, number of hidden neurons. [...] This leads us to consider the opposite limit of large input dimension and finite number of hidden units.
```

> [!notation]
> - $N$ — the dimension of the inputs. Here $N$ is an input dimension, not a width.

## Remarks

- This is the regime in which the [[teacher-student regression on Gaussian inputs]] is solved exactly: the overlaps between student and teacher weights concentrate, and the learning dynamics becomes a closed system of equations in the dimension.
- The source normalises the local field of a unit by $\sqrt{N}$, so a weight vector of unit norm gives an input field of order one at every dimension.
- It is the opposite of the infinite-width limits, in which the width grows and the dimension is fixed; the two limits do not imply each other.
