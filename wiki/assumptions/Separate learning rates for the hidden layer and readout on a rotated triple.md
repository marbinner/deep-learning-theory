---
type: assumption
summary: "Use simultaneous full-batch gradient steps on a two-layer network with one fixed step for the readout and another for the incoming weights and biases."
axis: [architecture, algorithm]
assumes: ["[[A rotated triple with independent label flips]]", "[[Zero readout and hidden biases for an odd target]]", "[[Squared loss]]", "[[Fixed finite width]]"]
models: ["[[Sparse parity]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Sparse parity]]", "[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

On [[A rotated triple with independent label flips]], use [[Hidden units with a linear odd part]] and [[Zero readout and hidden biases for an odd target]]. Use either [[ReLU]] or the smooth function $\varphi(z)=(z+\sqrt{z^2+1/4})/2$. Take the derivative of ReLU at zero to be zero when updating. At initialization require strict preactivation signs for ReLU on the finite input support.

Train all parameters by simultaneous full-batch steps on half the mean [[Squared loss|squared error]]. At each step use the same pre-update residuals and parameters for both layers. Use fixed positive steps $\eta$ for each readout $a_j$ and $\eta_1$ for both the incoming weight $w_j$ and the bias $b_j$. The steps may be functions of the initialization. At equal steps this is [[Gradient descent (definition)|gradient descent]] in the given coordinates.

## Remarks

Write $\gamma=\eta_1/(m\eta)$. With the readout step held fixed, keeping $\gamma$ fixed when changing width amounts to making the hidden step proportional to the width. This choice matters even when the new units are exact copies.

> [!notation]
> - $z$ — scalar activation argument, indexed for a unit's scaled input before the bias, and coefficient in the activation difference.
> - $\gamma$ — hidden step divided by width and readout step.
