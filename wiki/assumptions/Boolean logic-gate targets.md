---
type: assumption
summary: The target is a collection of Boolean 2-input logic gates, one on each output unit of the network.
axis: target
source: "[[meloux2025everything]]"
locator: "Section 4, 'Quantitative analysis'"
review: draft
---

The target is a collection of 2-input Boolean logic gates: the network has one output unit for each gate and is trained to compute every gate on the binary inputs.

```quote
We choose $n$ 2-input logic gates $L_{1},\ldots,L_{n}$, generate a multilayer perceptron (MLP) $N$ with layer sizes $(2,k,k,n)$, and train $N$ to implement the gates $L_{1},\ldots L_{n}$.
```

## Remarks

The list of gates is not given in the main text; the paper says the list is extended to include negations of the gates (NOR, NAND, NIMP and XNOR) in the multiple-task experiment of Section 4.1.2. In the XOR example the target is the single XOR gate.
