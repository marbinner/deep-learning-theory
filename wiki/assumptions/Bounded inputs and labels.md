---
type: assumption
aliases: [Bounded inputs and labels, The inputs and labels are bounded]
summary: The training inputs and labels are bounded, each input has norm O(1) and each label has absolute value O(1), as the source of the catapult results assumes throughout its analysis.
axis: data
source: "[[zhu2024quadratic]]"
locator: "Section 3"
review: draft
---

The training inputs and labels are bounded: the source assumes $\lVert x_i \rVert = O(1)$ and $|y_i| = O(1)$ for every training example $i \in [n]$, with the big-O with respect to the width $m$ as the source writes all its orders.

```quote
We assume $\|{\boldsymbol{x}}_{i}\|=O(1)$ and $|y_{i}|=O(1)$ for $i\in[n]$, and we assume the width of $f$ is much larger than the input dimension $d$ and the data size $n$, i.e., $m\gg\max\{d,n\}$.
```

## Remarks

- The source states this condition with [[Width much larger than the data]] in the same sentence of Section 3; this note records the data part so that the theorems that use it can name it, as that note records the regime part.
- The condition is on the size of the inputs and labels, not on their distribution: no assumption is made about where the examples come from, and the bound does not depend on the width.
- The theorems of [[zhu2024quadratic]] on the neural quadratic model hold under it together with the width condition; its Appendix I relates the tangent kernel at initialization to the input norm, $\lVert x\rVert^2/(2d) \le \lambda(0) \le 3\lVert x\rVert^2/(2d)$ with high probability, so the scale of the input sets the scale of the kernel that fixes the learning-rate thresholds.
