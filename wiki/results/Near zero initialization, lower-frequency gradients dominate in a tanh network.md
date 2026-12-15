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

Consider a one-hidden-layer tanh network with one-dimensional input and one-dimensional output, whose first-layer weight vector is initialized in a ball of radius $\rho$ around zero. For any two positive frequencies $\omega_1<\omega_2$ at which the target has nonzero Fourier coefficients, the gradient of the loss at $\omega_1$ is larger in absolute value than the gradient at $\omega_2$ for every parameter, except on a subset of the ball whose fraction is at most $C\exp(-c/\rho)$. When the target has only these two frequencies and the loss is $L(\omega_1)+L(\omega_2)$ trained by gradient descent, the loss at $\omega_1$ then decreases faster than the loss at $\omega_2$, except on a subset of the ball whose fraction is at most $C\exp(-c/\rho)$.

```quote
Consider a one hidden layer DNN with activation function $\sigma(x)=\tanh{x}$. For any frequencies $k_{1}$ and $k_{2}$ such that $|\hat{f}(k_{1})|>0$, $|\hat{f}(k_{2})|>0$, and $|k_{2}|>|k_{1}|>0$, there exist positive constants $c$ and $C$ such that for sufficiently small $\delta$, we have [...] where $B_{\delta}\subset\mathbb{R}^{m}$ is a ball with radius $\delta$ centered at the origin and $\mu(\cdot)$ is the Lebesgue measure.
```

> [!notation]
> - $\rho$ — the radius of the ball around zero in which the first-layer weight vector is initialized.
> - $C$, $c$ — positive constants that depend on the frequencies, the target amplitudes, the suprema of the output weights and of the biases, and the width.

## Proof

In the source. Theorem 1 bounds the measure of the parameter set on which the higher-frequency gradient fails to be smaller, using the Fourier transform of the shifted tanh activation and an estimate of the total length of the intervals of $w_j$ on which the inequality can hold, summed over the integers that index them. Theorem 2 turns the gradient inequality into an inequality between the time derivatives of the two loss components.

## Remarks

The result concerns the small-weight initialization, not a trained deep network; the source presents it as an idealized explanation of the frequency principle it observes. It writes the frequencies as `k_1` and `k_2`, and the radius as `\delta`, which is $\rho$ here. The gradient comparison of Theorem 1 ranges over every parameter $\theta_{lj}$ of the network, the output weights, the first-layer weights and the biases, while the ball is taken over the $m$ first-layer weights alone; the source's Remark after Theorem 1 lets the output weights and biases enter only through the constants $c$ and $C$.