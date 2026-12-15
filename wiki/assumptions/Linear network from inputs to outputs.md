---
type: assumption
summary: The student is a linear map from input vectors to output vectors with a matrix of weights, without a nonlinearity.
axis: architecture
models: ["[[Linear regression]]"]
source: "[[li2025optimal]]"
locator: "Section 3.1"
review: draft
---

The student is a linear network $y = M x$, where $x \in \mathbb{R}^d$ is an input, $y \in \mathbb{R}^q$ is its output, and $M$ is a matrix of weights trained across the tasks.

```quote
Let us consider the training of a linear network, $\bm{y}=W\bm{x}$, in this set of $P$ tasks.
```

> [!notation]
> - $M$ — the weight matrix of the linear network, mapping an input to an output; the source writes it `W`.
> - $q$ — the dimension of the output vector.

## Remarks

- The source writes the parameters as `W`; the wiki's $W$ is a layer of a multilayer network, so this condition writes the single linear map as $M$.
