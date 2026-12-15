---
type: assumption
summary: "All starts have the same weights except for the two edges from the unseen coordinate, and both final output weights start at zero."
axis: initialization
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

In [[A sparse two-layer network with two final units]] use the constant $C$ of [[A polynomial activation with a simple zero and a double zero]]. Initialize the first $s-1$ units by

$$a_i=w_i=1,\qquad c_i=C.$$

In the final units set

$$\alpha_1=\alpha_2=0,\qquad \omega_1=\omega_2=3/2,\qquad \xi=0,\qquad \rho_1,\rho_2\in[0,C].$$

Every pair $(\rho_1,\rho_2)$ in that square is allowed.

## Remarks

The two unknown weights are initial parameters of the model. The input on which they act vanishes on all training examples, so their gradient under the training loss is always zero.
