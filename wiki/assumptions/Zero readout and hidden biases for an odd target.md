---
type: assumption
summary: On a symmetric input law, the target is odd with no linear component and the initial hidden features have linear odd parts.
axis: initialization
assumes: ["[[Odd regression without a linear component]]", "[[Hidden units with a linear odd part]]", "[[Squared loss]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Sparse parity]]", "[[Predicting the learned function from early training]]"]
review: draft
---

Use [[Odd regression without a linear component]] with [[Hidden units with a linear odd part|a two-layer model with a linear odd part in its activation]] and half the [[Squared loss|squared loss]]. Initialize the readout weights and hidden biases at zero. Choose any fixed initial incoming weights at which the activation is three times continuously differentiable on a neighborhood of each preactivation on the support. All parameters are trainable.

## Remarks

For [[ReLU]], require all initial preactivations on the support to be nonzero. The activation difference is then linear with $c_0=1$, as it is also for $\varphi(z)=\log(1+\exp z)$. On independent uniform signs the product of three different coordinates is orthogonal to every linear function, also after an orthogonal rotation of the inputs.
