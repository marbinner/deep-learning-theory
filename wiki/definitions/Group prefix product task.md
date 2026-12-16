---
type: definition
kind: object
axis: [data, target]
summary: A sequence task whose input is a sequence of elements of a finite group and whose target at each position is their cumulative product.
source: "[[zhang2026recurrence]]"
locator: "Section 2, Tasks with explicit targets"
review: draft
---

The **group prefix product task** on a finite group $G$ takes a sequence $g_1,\ldots,g_N$ of elements of $G$ and asks for the cumulative product at every position: the target at position $i$ is

$$c_i = g_1 \circ \cdots \circ g_i = c_{i-1} \circ g_i, \qquad c_0 = 1_G,$$

where $\circ$ is the group composition and $1_G$ its identity. The input is the sequence of group elements and the target is the sequence of prefix products $c_1,\ldots,c_N$; both the model and the target see all positions, and the source's main groups are `S4`, `A5`, `S5` and `Z60`.

```quote
Our main task is a group prefix product. A group $G$ is a set of invertible operations with an associative composition $\circ$ and an identity operation $1_{G}$. Given operations $g_{1},\ldots,g_{n}$, the target at each position is their cumulative composition,

$$p_{0}=1_{G},\qquad y_{i}=p_{i}=g_{1}\circ\cdots\circ g_{i}=p_{i-1}\circ g_{i}.$$
```

> [!notation]
> - $G$ — the finite group whose elements are composed.
> - $N$ — the length of the input sequence; the source writes `n`, which is reserved for the number of training examples in the wiki.
> - $g_i$ — the $i$-th input group element.
> - $c_i$ — the cumulative product of the first $i$ input elements, the target at position $i$; the source writes it `p_i`, which is the number of parameters in the wiki.

## Remarks

- The source also studies parity, decimal increment and group sequence tasks in the same format; this definition is the group prefix product on which the budget and test-time-loop results are measured.
- The source writes the target at position $i$ as `y_i`; this note writes $c_i$ to avoid the wiki's $y$ for a training label and $p$ for the parameter count.
- Because associativity lets a model combine subproducts in parallel, the same targets admit both a serial accumulator and a parallel procedure; the task does not prescribe how many loops are used (Section 2).
