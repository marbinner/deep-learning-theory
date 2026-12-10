---
type: assumption
summary: The Gram matrix of the training inputs is invertible, which needs more input dimensions than training samples.
axis: data
source: "[[li2021statistical]]"
locator: "Section II.2"
review: draft
---

The $n \times n$ Gram matrix of the training inputs,

$$G_{xx} = \frac{1}{d} X X^\top,$$

is invertible, where $X \in \mathbb{R}^{n \times d}$ has the training inputs as its rows. This needs more input dimensions than samples, $n < d$, and it holds for generic inputs in that case.

> [!notation]
> - $G_{xx}$ — the $n \times n$ Gram matrix of the training inputs, $X X^\top / d$.

```quote
As can be seen from Eq.11
our results hold when the input kernel is full rank, which implies
$\alpha_{0}=P/N_{0}<1$. This condition is understandable, since for
$\alpha_{0}>1$ there is no $W$ that achieves zero training error
(in the linear networks). We denote $\alpha_{0}=1$ as the interpolation
threshold of our network (below which the training data can be exactly
matched). This threshold holds for generic input (i.e., such that
the rank of $K_{0}$ is $\min(P,N_{0})$)
```

## Remarks

- The source states it as the condition that the input kernel $K_0 = (\sigma_w^2 / d) X^\top X$ is of full rank, which implies that the ratio $n/d$ of samples to input dimensions is below one (Section II.2); the source writes the input matrix with one column per example, so its $X^\top X$ is $X X^\top$ here. It is needed for the training data to be matched exactly by a linear network at zero temperature.
- The condition is on the data alone: it says nothing about the targets, and it is not a distributional assumption on the inputs.
- [[zavatoneveth2022representation]] assume the same invertibility where they simplify the low-temperature kernel (Section 4.1).