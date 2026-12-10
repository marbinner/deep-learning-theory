---
type: definition
kind: object
summary: A directed acyclic graph whose leaves carry the input bits and their negations, with logic gates and one output node, that computes a function on bitstrings, with its size the number of its gates.
source: "[[merrill2022saturated]]"
locator: "Section 4"
review: draft
---

A **Boolean circuit** $C$ with $N$ inputs and one output is a directed acyclic graph. It has leaves for the input bits and their negations, with no incoming edges, and one output node, with no outgoing edges; every other node is a logic gate, typically AND or OR. The **size** $|C|$ of the circuit is the number of its gates. The circuit computes a function from $\{0,1\}^N$ to $\{0,1\}$ by assigning the input bits and their negations to the leaves and evaluating each gate in an order in which its inputs come first.

```quote
For a fixed $n$, a circuit is a computation graph, where leaves correspond to input bits $x_{i}$ and their negations $\neg x_{i}$, and the internal nodes are logic gates (typically $\wedge$ and $\vee$), with one labeled as the output node. [...] The circuit computes a function $f:\{0,1\}^{n}\to\{0,1\}$ by substituting the input values into the leaf nodes, propagating the computation through the graph, and returning the value of the output node.
```

> [!notation]
> - $C$ — a Boolean circuit.
> - $N$ — the number of input bits of a circuit.

## Remarks

The source reviews the definition in Section 4; it writes the input length as `n`, and this note writes it as $N$ because $n$ is the wiki's number of training examples. The source defines size as the number of gates, and this note follows it. A circuit computes on inputs of one fixed length, which is why a language is decided by a family of circuits.
