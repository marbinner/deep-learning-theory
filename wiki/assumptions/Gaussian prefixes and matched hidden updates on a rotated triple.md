---
type: assumption
summary: "Couple widths by prefixes of one sequence of independent Gaussian hidden weights, and match the readout step and the hidden step per unit across widths."
axis: [initialization, algorithm]
assumes: ["[[Separate learning rates for the hidden layer and readout on a rotated triple]]"]
models: ["[[Sparse parity]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Sparse parity]]", "[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

Use [[Separate learning rates for the hidden layer and readout on a rotated triple]] with the smooth activation

$$\varphi(z)=\frac{z+\sqrt{z^2+1/4}}2.$$

Draw an infinite sequence of independent standard Gaussian vectors in $\mathbb{R}^d$, independently of the data. Width $m$ uses the first $m$ as incoming weights. All initial readouts and biases vanish. Keep the task and the training sample the same across widths.

Compare two choices of steps. In both, the readout step $\eta>0$ is the same across widths.

- **Matched steps.** Set $\eta_1=m\gamma\eta$ for the incoming weights and biases, with one fixed $\gamma>0$.
- **Equal steps within each model.** Set $\eta_1=\eta$, or $\gamma=1/m$.

Hold each step constant throughout its run. In an asymptotic comparison of sample sizes, keep the widths fixed and condition on the initial vectors. A separate large-width comparison concerns a sequence of these fixed-width systems.

> [!notation]
> - $z$ — scalar activation argument, indexed for a unit's scaled input before the bias, and coefficient in the activation difference.

## Remarks

With matched steps the rule for updating an individual unit written in terms of its readout times $\sqrt m$ is independent of width, given the same residuals. See [[Widening by copying units can preserve every gradient descent prediction]]. Adding independent units changes the set of features available at initialization.
