---
type: assumption
aliases: [Width much larger than the data, The width dominates the data]
summary: The width of the model is much larger than both the input dimension and the number of training examples, so both are treated as constants against the width.
axis: regime
source: "[[zhu2024quadratic]]"
locator: "Section 3, before Section 3.1"
review: draft
---

The width $m$ of the model satisfies $m \gg \max\{d, n\}$, where $d$ is the input dimension and $n$ the number of training examples, so that the source treats $d$ and $n$ as constants against the width and writes every order of growth with respect to $m$.

```quote
We assume $\|{\boldsymbol{x}}_{i}\|=O(1)$ and $|y_{i}|=O(1)$ for $i\in[n]$, and we assume the width of $f$ is much larger than the input dimension $d$ and the data size $n$, i.e., $m\gg\max\{d,n\}$. Hence, $d$ and $n$ can be regarded as small constants. In the whole paper, we use the big-O and small-o notation with respect to the width $m$.
```

## Remarks

- This is the regime condition of [[zhu2024quadratic]]'s analysis of the neural quadratic model, stated in Section 3 before its theorems rather than as a named assumption; the note records it as a condition so that the theorems' notes can name it.
- The condition is on the width against the data, not on the width alone: [[Wide hidden layers]] takes the width to infinity with the data fixed, and [[Number of samples much larger than the input dimension]] compares the sample count with the dimension. Here the two are compared with the width together.
- The source states it together with bounded inputs and labels, $\lVert x_i\rVert = O(1)$ and $|y_i| = O(1)$; those are conditions on the data rather than on the regime, and the theorems that use this condition name them where they are used.