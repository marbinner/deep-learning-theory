---
type: assumption
summary: The matrix whose rows are the test input and the training inputs has full column rank, which needs at least as many input dimensions as test and training inputs together.
axis: data
source: "[[bassetti2025feature]]"
locator: "Section 3.2, Proposition 6"
review: draft
---

Let $x'$ be a test input and $x_1, \dots, x_n$ the training inputs, and let $\tilde X$ be the $(n+1) \times d$ matrix whose rows are $x'$ and the training inputs. The Gram matrix $\tilde X \tilde X^\top$ is invertible. This needs at least as many input dimensions as the test and training inputs together, $d \ge n+1$, and it holds for generic inputs in that case.

> [!notation]
> - $\tilde X$ — the $(n+1) \times d$ matrix whose rows are the test input and the training inputs.

```quote
In the next result we assume that the matrix
$\tilde{X}=[\mathbf{x}^{0},\mathbf{x}^{1},\dots,\mathbf{x}^{P}]$
is full rank. [...]

Let $p_{\mathrm{pred}}(\mathbf{s}_{0}|\mathbf{y}_{1:P},\mathbf{x}_{0},X)$
be the posterior predictive of
the FC-DLN and assume that
$\det(\tilde{X}^{\top}\tilde{X})>0$.
```

## Remarks

- The source collects the test and training inputs in a matrix with one column per example, so its $\tilde X^\top \tilde X$ is $\tilde X \tilde X^\top$ here.
- This condition implies [[Full-rank input Gram matrix]]: the training inputs alone are then of full rank. It adds the test input to the matrix, so it also requires the test input to be linearly independent of the training inputs.
- It makes the Gaussian process regression at the test input well defined, which is what the posterior predictive formula of Proposition 6 uses.