---
type: definition
kind: object
axis: [architecture]
summary: A function that sums one bump around each training input, weighted by its label, and is therefore determined by the sample.
source: "[[bubeck2023universal]]"
locator: "Remark 1.1"
review: draft
---

Given inputs $x_1, \dots, x_n$ in $\mathbb{R}^d$, labels $y_1, \dots, y_n$, and a smooth bump function $g$ of one variable that is equal to one at zero and vanishes at every argument at least one, the **sum of radial basis functions** of the sample is

$$f(x) = \sum_{i=1}^{n} g\left(\lVert x - x_i \rVert\right) y_i .$$

When the points of the sample are pairwise at distance at least one, every other term of the sum vanishes at $x_i$, so $f(x_i) = y_i$: on such a sample the function interpolates whatever the labels are. It is determined by the $n(d+1)$ numbers that make up the sample, the $d$ coordinates and the label of each point.

```quote
we may fix a smooth bump function $g:\mathbb{R}^{+}\to\mathbb{R}$ with $g(0)=1$ and $g(a)=0$ for $a\geq 1$, and then interpolate using the sum of radial basis functions

$$f(x)=\sum_{i=1}^{n}g(||x-x_{i}||)\cdot y_{i}.$$
```

> [!notation]
> - $g$ — the bump function: smooth, equal to one at zero and vanishing from one on.

## Remarks

- The function is a condition on the architecture in the sense in which the wiki uses that word: it is the function class that the model can compute, and a statement about it is a statement about that class and no other.
- Its Lipschitz constant is bounded when the bumps do not overlap: at each input at most one term contributes, and each term is a function of the distance to its own point. When bumps overlap they add their gradients, so the constant depends on the separation of the points and not on the sample size alone.
