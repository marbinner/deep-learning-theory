---
type: assumption
summary: Every label lies in the interval from minus one to one.
axis: target
source: "[[bubeck2023universal]]"
locator: "Theorem 4"
review: draft
---

Every label lies in the interval $[-1,1]$: the sample is a sequence of input-output pairs in $\mathbb{R}^d \times [-1,1]$.

```quote
Let $\mathcal{F}$ be a class of functions from $\mathbb{R}^{d}\to\mathbb{R}$ and let $(x_{i},y_{i})_{i\in[n]}$ be i.i.d. input-output pairs in $\mathbb{R}^{d}\times[-1,1]$.
```

## Remarks

- The bound is what gives the interpolation construction of [[a radial basis interpolant attains the parameter bound]] its constant: two labels differ by at most two, so a map from points at pairwise distance at least one to their labels is two-Lipschitz.
- It is weaker than [[binary labels in plus or minus one]], which fixes every label to be either plus one or minus one; a statement that assumes this one holds for labels anywhere on the interval.
