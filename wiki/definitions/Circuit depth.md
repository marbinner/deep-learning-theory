---
type: definition
kind: quantity
summary: The length of the longest path from an input node to the output node of a Boolean circuit, the quantity that stands for its parallel runtime.
source: "[[merrill2022saturated]]"
locator: "Section 4"
review: draft
---

The **depth** $D$ of a [[Boolean circuit]] is the length of the longest path from an input node to the output node.

```quote
Two important notions of complexity for a circuit are its size and depth. The size of a circuit is the number of gates. The depth is the longest path from an input node to the output node. For a circuit family, both quantities can be expressed as functions of the input size $n$.
```

> [!notation]
> - $D$ — the depth of a Boolean circuit: the length of the longest path from an input node to its output node.

## Remarks

Size and depth trade off against each other: a circuit of small depth has few sequential steps and is the model of a fast parallel computation, while its size counts the total work. The source makes this reading explicit, saying that "the depth of a circuit corresponds to the runtime of a program on an idealized, fully parallel computer" ([[merrill2022saturated]], Section 4).
