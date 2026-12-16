---
type: definition
kind: procedure
summary: A feedback alignment training rule in which each hidden layer receives the output error directly through its own fixed random matrix.
axis: algorithm
source: "[[nokland2016direct]]"
locator: "Section 2, Eq. (8)"
uses: ["[[Feedback alignment]]"]
review: draft
---

**Direct feedback alignment** is a training procedure that differs from [[Feedback alignment]] in how the error reaches a hidden layer: every hidden layer receives the output error $e$ directly through its own fixed random matrix $F^{(l)}$, rather than through a chain of feedback matrices from the layer above. With $\varphi$ the activation and $a^{(l)}$ the pre-activation of layer $l$, the update direction for the hidden layer is $F^{(l)} e$, multiplied entrywise by $\varphi'(a^{(l)})$.

> [!notation]
> - $F^{(l)}$ — the fixed random feedback matrix that maps the output error directly to the pre-activation of hidden layer $l$.
> - $a^{(l)}$ — the pre-activation vector of hidden layer $l$.
> - $e$ — the output error at the output layer.

```quote
where $B_{i}$ is a fixed random weight matrix with appropriate dimension. For DFA, the hidden layer update directions are calculated as

$$\delta a_{2}=(B_{2}e)\odot f^{\prime}(a_{2}),\;\delta a_{1}=(B_{1}e)\odot f^{\prime}(a_{1})$$

(8)
```

## Remarks

The source writes the per-layer feedback matrices as `B_i` and the update directions as `\delta a_i`. In both feedback alignment and direct feedback alignment the feedback matrices are fixed and random; the difference is whether the error passes through the stack of feedback matrices or reaches each layer directly.
