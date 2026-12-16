---
type: definition
kind: object
axis: target
summary: A function of many variables built as a binary tree of compositions of functions of two variables, each with bounded derivatives.
source: "[[poggio2017why]]"
locator: "Section 3.2"
review: draft
---

Let $d$ be the input dimension, an integer power of two, and $s \ge 1$ an integer, and let $\mathcal{W}^{s,\infty}([-1,1]^2)$ be the [[Sobolev space (definition)|Sobolev space]] of order $s$ on the square with the norm of a function the sum of the suprema of its derivatives up to order $s$. A **hierarchically local compositional function** is a function of $d$ variables built by composing constituent functions $h_v$ along a binary tree with $d$ leaves, every constituent function $h_v$ being a function of two variables whose norm in $\mathcal{W}^{s,\infty}([-1,1]^2)$ is at most one. The source calls this class `W_m^{n,2}`.

> [!notation]
> - $h_v$ — a constituent function of the binary tree: a function of the two variables that enter the node $v$.
> - $v$ — a node of the binary tree.

```quote
Let $m\geq 1$ be an integer, and $W_{m}^{n}$ be the set of all functions of $n$ variables with continuous partial derivatives of orders up to $m<\infty$ such that $\|f\|+\sum_{1\leq|{\bf k}|_{1}\leq m}\|D^{\bf k}f\|\leq 1$, where $D^{\bf k}$ denotes the partial derivative indicated by the multi-integer ${\bf k}\geq 1$, and $|{\bf k}|_{1}$ is the sum of the components of ${\bf k}$. [...] For the hierarchical binary tree network, the analogous spaces are defined by considering the compact set $W_{m}^{n,2}$ to be the class of all compositional functions $f$ of $n$ variables with a binary tree architecture and constituent functions $h$ in $W_{m}^{2}$.
```

## Remarks

- The source writes the input dimension as `n` and the order of smoothness as `m`; this note writes $d$ and $s$, because $n$ is the number of samples and $m$ the width in this wiki. The source's domain is $[-1,1]^n$, which is the square $[-1,1]^2$ at each constituent node.
- The class is the hierarchical local case of a target on a composition graph; [[poggio2017why]] states a more general version in its Section 4 for a directed acyclic graph of constituent functions.
- The weight sharing that turns a convolutional network into a tree in which all nodes of a level compute the same function is not part of this definition: the constituent functions $h_v$ are separate functions at different nodes.
