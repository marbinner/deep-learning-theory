---
type: assumption
aliases: [Inputs of norm at most one, Bounded inputs]
summary: Every input has Euclidean norm at most one.
axis: data
source: "[[malach2020proving]]"
locator: "Section 1.2"
review: draft
---

Every input has Euclidean norm at most one: the input space is $\mathcal{X} = \{x \in \mathbb{R}^d : \lVert x \rVert \le 1\}$. Nothing is assumed about how the inputs are distributed in it.

```quote
The assumption that $\|x\|\leq 1$ is made for simplicity. It can be readily extended to $\|x\|\leq r$ for any $r$ at the cost of having the network size depend polynomially on $r$.
```

## Remarks

[[Inputs on the unit sphere]] is the case in which every input has norm exactly one.
