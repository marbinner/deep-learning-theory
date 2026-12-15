---
type: assumption
summary: "An attention classification data set in which every sequence has a unique optimal token and one matrix gives every non-optimal token a margin of one below its optimal token."
axis: data
source: "[[sheen2024implicit]]"
locator: "Assumption 1"
review: draft
---

The data is a set of $n$ binary-classification sequences $\{(X_i, z_i, y_i)\}_{i=1}^n$, each $X_i$ a sequence of tokens $x_{il}$ and $z_i$ its query. The [[Token-separating data]] condition holds when the optimal token $\mathrm{opt}(i)$ of every sequence is unique, and there is one matrix $W_\star$ with

$$(x_{i,\mathrm{opt}(i)} - x_{il})^\top W_\star z_i \ge 1 \quad \text{for every non-optimal token } l \ne \mathrm{opt}(i) \text{ of every sequence } i .$$

The source cites [[tarzanagh2023transformers]] for the observation that this holds for data with Gaussian noise once the dimension is larger than the sequence length and the number of sequences.

> [!notation]
> - $\mathrm{opt}(i)$ — the optimal token of sequence $i$: the token with the largest score under the fixed head.
> - $W_\star$ — a matrix that separates the optimal token of every sequence from its other tokens by a margin of one.
> - $z_i$ — the query of sequence $i$.

```quote
For the binary classification data $\{(X_{i},z_{i},y_{i})\}_{i=1}^{n}$, the optimal token $\mathrm{opt}(i)$ is unique for all $i\in[n]$. Furthermore, there exists a matrix $W_{*}\in\mathbb{R}^{d\times d}$ such that $\left(x_{i,\mathrm{opt}(i)}-x_{il}\right)^{\top}W_{*}z_{i}\geq 1$ for all $l\neq\mathrm{opt}(i)$, $i\in[n]$.
```

## Remarks

- The condition restricts the data only. Its constraint is the same inequality as the one of the [[Attention support vector machine problem]], so the condition says a matrix separates every sequence's optimal token from its other tokens by a margin of one.
- It is a condition on the token geometry through the query $z_i$, not on the labels alone, so it is not the same as [[Linearly separable data|linear separability]] of the labels; the source states it as the separability assumption of the attention setting, citing [[tarzanagh2023margin]], [[tarzanagh2023transformers]] and [[vasudeva2024implicit]].