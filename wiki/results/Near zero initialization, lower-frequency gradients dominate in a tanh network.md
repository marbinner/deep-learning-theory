---
type: result
summary: For a one-hidden-layer tanh network initialized near zero, the gradient of the loss at a lower frequency dominates the gradient at a higher frequency except on an exponentially small set of parameters.
rigor: proved
kind: theorem
provenance: published
source: "[[xu2020frequency]]"
locator: "Theorems 1 and 2"
uses: ["[[Frequency of a function]]"]
review: draft
---

Consider a one-hidden-layer tanh network with real inputs and outputs, whose first-layer weight vector is initialized in a ball of radius $\rho$ around zero. For any two positive frequencies $\omega_1<\omega_2$ at which the target has nonzero Fourier coefficients, the gradient of the loss at $\omega_1$ is larger in absolute value than the gradient at $\omega_2$ for every parameter, except on a subset of the ball whose fraction is at most $C\exp(-c/\rho)$. When the target has only these two frequencies, gradient descent then decreases the loss at $\omega_1$ faster than the loss at $\omega_2$.

> [!notation]
> - $\rho$ — the radius of the ball around zero in which the first-layer weight vector is initialized.
> - $C$, $c$ — positive constants that depend on the frequencies, the target amplitudes and the width.

## Proof

In the source. Theorem 1 bounds the measure of the parameter set on which the higher-frequency gradient fails to be smaller, using the Fourier transform of the tanh activation and a counting argument over the weights. Theorem 2 turns the gradient inequality into an inequality between the time derivatives of the two loss components.

## Remarks

The result concerns the small-weight initialization, not a trained deep network; the source presents it as an idealized explanation of the frequency principle it observes. It writes the frequencies as `k_1` and `k_2`, and the radius as `\delta`.