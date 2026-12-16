---
type: assumption
summary: The number of hidden units K stays of order one while the input dimension grows, so that the ratio of hidden units to input dimension tends to zero.
axis: regime
source: "[[aubin2019committee]]"
locator: "Section 4.2"
models: ["[[Committee machine]]"]
review: draft
---

The number of hidden units $K$ of the [[Committee machine (definition)|committee machine]] stays of order one as the input dimension $d$ grows, and the input dimension is taken to infinity: $K/d \to 0$. The sample complexity $\alpha = m/n$ is any fixed value in the case the source treats, which is $K = \Theta(1)$ with $n \to \infty$. The hidden width is therefore never a size that grows with the dimension in this limit.

```quote
Quite interestingly, it is possible to work out the solution of the replica formula in the large $K$ limit (thus taken after the large $n$ limit, so that $K/n$ vanishes).
```

> [!notation]
> - $\alpha$ — the sample complexity: the number of samples per input dimension.

## Remarks

- The source writes the input dimension `n` and the number of hidden units `K`; this wiki writes $d$ for the input dimension and $K$ for the number of hidden units, so that the condition is $K/d \to 0$ where the source has `K/n` vanishing.
- The source's large-$K$ analysis of the specialization transition takes the limit of $K$ after that of the dimension (Section 4.2), so its statements hold under this condition; its Theorem 3.1 is a limit with the number of hidden units fixed, and its extension to multi-layer settings keeps the number of layers and the hidden neurons per layer constant (Section 6).
- This is not [[large input dimension with a finite number of hidden units]], which comes from a source on two-layer networks trained by one-pass SGD and keeps the number of hidden units at a finite number; the two conditions agree on what the width does but come from different sources and different limits of the samples. It also does not imply or follow from [[width and input dimension grow together]], in which the width grows with the dimension.
- The case the source leaves open is the opposite one, in which the number of hidden units grows with the input dimension at a fixed ratio: "an important open case is the one where the number of samples per dimension $\alpha=\Theta(1)$ and also the size of the hidden layer per dimension $K/n=\Theta(1)$ as $n\to\infty$, while in this paper we treated the case $K=\Theta(1)$ and $n\to\infty$" (Section 6). A statement about that scaling names no condition here.
