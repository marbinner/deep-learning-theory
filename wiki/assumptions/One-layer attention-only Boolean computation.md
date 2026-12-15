---
type: assumption
summary: "The model is a one-layer attention-only transformer that reads a Boolean input as a token sequence with a dedicated query token and computes one Boolean bit exactly, with unbounded embedding dimension and numerical precision."
axis: architecture
source: "[[rajaraman2026head]]"
locator: "Section 2, Definition 1"
review: draft
---

The model is a one-layer, attention-only transformer that reads a Boolean input of $N$ bits as the token sequence $x_1\cdots x_N\,?$ — the $N$ bit tokens followed by a fixed query token `?` — and predicts one output bit at the query position, computed exactly (not approximately). The embedding dimension, the numerical precision and every other resource are unbounded; only the number $J$ of heads is counted. The embedding of each token may be any vector (the joint regime) or a token part plus a position part (the additive regime); every additive model is a joint model. The two-logit arg-max read-out and the affine scalar read-out compute exactly the same Boolean functions at every head count (the source's Theorem 8).

```quote
We study a one-layer, attention-only transformer that reads a Boolean input and predicts one output bit. [...] Fix $n$ and present $x=(x_{1},\ldots,x_{n})\in\{0,1\}^{n}$ as the sequence $x_{1}x_{2}\cdots x_{n}\,?$, where $?$ is a fixed query token. [...] In the general joint regime the vectors $v_{b,i}$ are unrestricted; the additive regime requires $v_{b,i}=\tau_{b}+\pi_{i}$. Thus every additive model is a joint model.
```

> [!notation]
> - $J$ — the number of heads of the layer; the source writes it `k`, which this wiki gives to a further index or a count.
> - $N$ — the number of input bits; the source writes it `n`, which this wiki gives to the number of training examples.

## Remarks

- The condition restricts the architecture alone: it says nothing about the data, the target, the initialization, the objective, the algorithm or the regime. The target function is the Boolean function the model computes exactly, on every input of the cube.
- Unbounded dimension and precision are part of the condition: the lower bounds of [[rajaraman2026head]] hold even with both unbounded, so a head count cannot be traded for either analog resource.
- This is the model of the exact head-complexity results of [[rajaraman2026head]] and [[viswanathan2026formally]]; it differs from the single-layer transformer of [[yu2025effect]], which has a feed-forward block and approximates rather than computes.
