---
type: definition
kind: object
axis: architecture
summary: A transformer that applies one shared block of weights repeatedly to its hidden state, with the original input available at each loop.
source: "[[yang2024looped]]"
locator: "Section 4.1"
architectures: ["[[Transformers]]"]
review: draft
---

A **looped transformer** is a transformer that applies one block of weights repeatedly rather than a stack of distinct layers. With $M$ the transformer block, $P$ the input prompt and $Y_k$ the output after $k$ loop iterations, it computes

$$Y_{k+1} = M(Y_k; P)$$

from an initial state $Y_0$. The same block $M$ is used at every loop, so the weights do not depend on the loop index $k$. A common variant injects the input at every loop, written $Y_{k+1}=M(Y_k+P)$; the without-injection form is the weight-tying variant. The number of loops may be fixed, tied to the input length, or chosen at evaluation time.

```quote
Reusing some notation, let $P$ represent the inputs to the transformer model $M(\cdot)$, and let $Y_{t}$ be the output after applying $M(\cdot)$ for $t$ iterations. In a general form, a looped transformer can be represented as $Y_{t+1}=M(Y_{t};P)$, $\forall t$.
```

> [!notation]
> - $M$ — the transformer block applied at every loop.
> - $P$ — the input prompt of the transformer.
> - $Y_k$ — the hidden output after $k$ loop iterations.

## Remarks

- The source writes the loop index as `t`; this note writes it $k$ because $t$ is training time in the wiki's notation.
- The definition covers weight-tied looped transformers without input injection, the input-injected looped transformers of [[fan2025]] and [[yang2024looped]], and the tied and untied comparisons of [[sesodia2026inside]] where the tied model is the looped case.
- Expressivity questions about looped transformers are collected on [[Looped transformers]].
