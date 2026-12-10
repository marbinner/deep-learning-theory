---
type: assumption
summary: No two examples with the same input carry different labels, so that a predictor can fit the training set exactly.
axis: [data, target]
source: "[[manoj2023interpolation]]"
locator: "Section 2, Eq. (2.1)"
review: draft
---

No two examples with the same input carry different labels: for two independent draws $(x, y)$ and $(x', y')$ from the source distribution $\mathcal{D}$, the probability that $x = x'$ and $y \neq y'$ is zero. This holds when the label is a deterministic function of the input, and it holds for a noisy label whenever the distribution of the inputs is non-atomic. The condition is joint on the data and the target because it relates the inputs to how the labels arise.

```quote
In order to discuss interpolation learning, we must ensure it is always indeed possible to interpolate. This is the case if we never encounter the same instance $x$ with different labels, i.e.

$$\mathsf{Pr}\left[X=X^{\prime}\wedge Y\neq Y^{\prime}\right]=0\quad\textrm{ for}\quad(X,Y),(X^{\prime},Y^{\prime})\sim\textrm{ i.i.d. }\mathcal{D}.$$

(2.1)

We will thus always assume (2.1). This is the case when $Y$ is a deterministic function of $X$. But we are particularly interested in noisy settings, in which case (2.1) holds if $\mathcal{D}$ is non-atomic, i.e. $\mathsf{Pr}\left[X=X^{\prime}\right]=0$.
```

## Remarks

- The source allows the inputs to be infinite bit strings, so that a distribution over them can be non-atomic; a finite string is padded with zeros.
- The condition is what makes the interpolating rule of the page defined at all: without it a training set can contain the same input twice with two labels, and no predictor fits it exactly.
