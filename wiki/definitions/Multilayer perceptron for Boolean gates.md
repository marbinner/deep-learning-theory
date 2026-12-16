---
type: definition
kind: object
summary: A fully connected network with input size 2, two hidden layers of width k and one output unit per target 2-input Boolean logic gate.
axis: architecture
source: "[[meloux2025everything]]"
locator: "Section 4, 'Quantitative analysis'"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

A **multilayer perceptron for Boolean gates** is a [[Multilayer perceptron|multilayer perceptron]] with layer sizes $(2, k, k, n_{\mathrm{g}})$: two Boolean inputs, two hidden layers each of width $k$, and $n_{\mathrm{g}}$ output units, one for each of $n_{\mathrm{g}}$ target 2-input Boolean logic gates.

```quote
We choose $n$ 2-input logic gates $L_{1},\ldots,L_{n}$, generate a multilayer perceptron (MLP) $N$ with layer sizes $(2,k,k,n)$, and train $N$ to implement the gates $L_{1},\ldots L_{n}$.
```

> [!notation]
> - $n_{\mathrm{g}}$ — the number of target 2-input logic gates, written `n` in the source; $k$ is the width of each of the two hidden layers.

## Remarks

The source studies this family in Section 4, with the width $k$ varied from 2 to 5 and the number of target gates up to 6 in the multiple-task experiment. It does not report the activation function or the initialization in the main text.
