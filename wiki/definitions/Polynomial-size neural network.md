---
type: definition
kind: object
summary: A feed-forward network whose number of vertices and edges is polynomial in the input dimension.
axis: architecture
source: "[[abbe2019provable]]"
locator: "Definition 2 and Theorem 1"
review: draft
---

A **polynomial-size neural network** is a feed-forward network with a single output vertex, a constant vertex, $d$ input vertices and a number of vertices and edges that is polynomial in the input dimension $d$. Its activation is a fixed function applied at every non-input vertex, and its output is the value at the output vertex.

```quote
A neural net is a pair of a function $f:\mathbb{R}\rightarrow\mathbb{R}$ and a weighted directed graph $G$ with some special vertices and the following properties. First of all, $G$ does not contain any cycle. [...] For each $n>0$, let $(f,g)$ be a neural net of polynomial size in $n$ such that each edge weight is recorded using $O(\log(n))$ bits of memory.
```

## Remarks

- The source writes the input dimension as `n`; this wiki writes it $d$.
- The definition fixes the size but not the depth, the width or the activation. A polynomial-size network can represent every Boolean function that a Turing machine computes in polynomial time (Section 1, citing Parberry 1994 and Shalev-Shwartz and Ben-David 2014), so the failure results are not about expressivity.
- The number of bits used to record a weight is part of the algorithm condition, not of this definition.
