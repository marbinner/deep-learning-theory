---
type: result
summary: "In four polynomial networks the stopping probe gap stays near one half as the observed time to exceed one hundredth rises from less than one to over seventy."
rigor: empirical
experiment: polynomial-probe-delay
assumes: ["[[A sparse two-layer network with two final units]]", "[[Training a polynomial network on overlapping inputs and auxiliary examples]]", "[[A pair of unobserved input weights at a zero readout]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Fixed step integration to a loss threshold or a time limit]]"]
models: ["[[Two-layer network]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

Use the two starts in [[Exponentially many initial derivatives can be necessary in a two-layer polynomial network]], with the same training examples and half the sum of [[Squared loss|squared errors]]. Approximate [[Gradient flow (definition)|gradient flow]] by [[Fixed step integration to a loss threshold or a time limit]]. Define the signed gap as the prediction at $x'$ for $(\rho_1,\rho_2)=(0,C)$ minus that for $(C,0)$.

In the simulation the first fine-grid times with gap strictly above $0.01$ are as follows, each within $10^{-6}$ of the listed value.

| Main examples $s$ | First time |
| --- | --- |
| 2 | 0.44 |
| 4 | 2.165 |
| 8 | 11.38 |
| 16 | 77.1775 |

For each size the coarse-grid time differs by at most $0.00251$. On both grids at all four sizes the stopping loss is at most $10^{-15}$ and the stopping gap is within $10^{-6}$ of $0.5084562$.

## Method

Integrate once per size and step because the two runs have identical training dynamics. For the first $s-1$ units use $w_i-1$ and $a_i-1$ as state variables. The auxiliary input weight stays at $C$, found by 60 bisections of the sign change of the activation derivative between $2$ and $2.99$. Compute the two responses in [[A polynomial activation with a simple zero and a double zero]] in factored form, retaining the square of the displacement in the response to the next row. In this way tiny displacements need not be recovered by subtracting nearly equal numbers.

For the final two units integrate $\alpha_1,\alpha_2,\omega_1,\omega_2+\xi$ in training time. The two parameters in the sum receive equal updates, so the derivative of their sum is twice that of either one. Read out $\kappa(\alpha_2-\alpha_1)$. See [[Convergence and transfer between successive examples in a polynomial network]] for the dynamics. The implementation uses double precision and no random draws.

## Remarks

These are times on two numerical grids for four finite systems. The agreement between grids is a check on the calculation. It does not establish a rate of growth for the crossing time. The exact derivative order describes behavior at time zero.
