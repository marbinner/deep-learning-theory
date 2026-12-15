---
type: assumption
summary: Every training label is either plus one or minus one.
axis: target
source: "[[shan2021theory]]"
locator: "Section 6.1 and Appendix E.4"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Every training label is either plus one or minus one, $y_i \in \{-1, 1\}$. The labels have norm $\lVert y \rVert^2 = n$, which makes $y/\lVert y \rVert$ a unit vector and the ratio of the growth in the label direction to the average over directions of order $n$.

```quote
The input vectors were sampled from an $N$-dimensional Gaussian distribution $\mathcal{N}(\bm{0},1/\sqrt{N}\mathbb{I})$ and the labels were random binary labels $y^{\mu}\in{-1,1}$ with equal probability.
```

## Remarks

- The source also states the labels in the main text as `y^\mu \in {-1, 1}` (Section 6.1), and writes the norm of the labels as `P` in the derivation of Eq. (16); this note writes it $n$, the number of training examples.
- A [[Binary classification task]] fixes that there are two labels but not their values; this condition fixes the values to be symmetric about zero, which the growth rates of the two-layer result use.
