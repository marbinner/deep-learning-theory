---
type: definition
summary: A scalar sum of hidden cubic or rectified units evaluated on an orthogonal image of the uniform sign cube.
kind: object
axis: architecture
assumes: ["[[Uniform Boolean inputs]]"]
models: ["[[Sparse parity]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Sparse parity]]"]
review: draft
---

Let $v$ have [[Uniform Boolean inputs|independent uniform sign coordinates]] and observe $x=A v$ for a fixed orthogonal matrix $A$. On this domain consider scalar predictors of the form

$$g(x)=\sum_{j=1}^{m} a_j\varphi(w_j^\top x+b_j).$$

Use the cube $\varphi(z)=z^3$ with zero hidden biases, or [[ReLU]] $\varphi(z)=\max(0,z)$ with or without hidden biases. There is no output bias. Factors scaling the input weights or the readout can be absorbed into their values.

> [!notation]
> - $v$, $A$ — latent Boolean vector and orthogonal map to observed coordinates.
> - $a_j$, $z$ — output weight and activation argument.
> - $g$ — fitted predictor.
