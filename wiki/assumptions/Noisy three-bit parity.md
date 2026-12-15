---
type: assumption
summary: "The label is the product of three independent uniform signs flipped with probability one quarter."
axis: target
assumes: ["[[Uniform Boolean inputs]]"]
models: ["[[Sparse parity]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Sparse parity]]", "[[Predicting the learned function from early training]]"]
review: draft
---

Draw three [[Uniform Boolean inputs|independent uniform signs]] per input. The label is their product flipped with probability $1/4$ independently on each draw and independently of the input. With coordinate indices,

$$f^\star(x)=\mathbb E[y\mid x]=\beta x_1 x_2 x_3,\qquad \beta=1/2.$$

> [!notation]
> - $\beta$ — conditional mean label on positive-product vertices.
