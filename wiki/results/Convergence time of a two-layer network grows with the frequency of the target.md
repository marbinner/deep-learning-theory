---
type: result
summary: In the linearized two-layer model on the unit sphere, the time to learn a component grows as the square, cube or d-th power of its frequency, on the circle, the two-sphere or the d-dimensional sphere.
rigor: heuristic
provenance: published
source: "[[basri2019convergence]]"
locator: "Sections 4.1 and 4.2"
assumes: ["[[Inputs uniform on the unit sphere]]", "[[Two-layer ReLU network in the lazy regime]]", "[[Gaussian first layer with a fixed second layer of random signs]]", "[[Bias through a constant input coordinate]]", "[[No explicit regularization]]"]
independent-of: [target]
shows: ["[[Spectral bias]]"]
uses: ["[[Frequency of a function]]"]
review: draft
---

In the linearized model of a [[two-layer ReLU network in the lazy regime]] with [[inputs uniform on the unit sphere]], trained from a [[Gaussian first layer with a fixed second layer of random signs]], a target component at [[frequency of a function|frequency]] $\omega$ is learned at a rate set by the corresponding eigenvalue of the kernel. The source predicts the following convergence times.

- On the circle, with a [[Bias through a constant input coordinate|bias term]] the eigenvalue of a frequency decays as $\lvert\omega\rvert^{-2}$, and the time to reach a fixed error grows as $\lvert\omega\rvert^2$.
- On the two-sphere, the time grows as about the cube of the frequency.
- In higher dimensions the source expects the exponent to grow with the dimension.

The experiments with shallow and deep networks estimate exponents close to these values. With a bias term every frequency is present; without one, the odd frequencies above one are absent, as [[A bias-free two-layer ReLU network cannot represent odd frequencies above one]] states.

```quote
Combined with (4.1) we get that asymptotically in $k$ the convergence time should grow quadratically for all frequencies. [...] These times increase roughly as $k^{3}$, matching our predictions in (25) and (26). We further estimated numerically the anticipated convergence times for data of higher dimension. As the figure shows (right panel), convergence times are expected to grow roughly as $k^{d}$.
```

## Derivation

The training error along an eigenvector decays geometrically at a rate set by its eigenvalue, so the time to a fixed error is inversely proportional to that eigenvalue. The source computes the eigenvalues of the expected Gram matrix: on the circle they decay as the inverse square of the frequency, on the two-sphere as the inverse cube, and in higher dimensions as an inverse power that grows with the dimension. The experiments train two-layer networks, a five-hidden-layer network and a ten-hidden-layer residual network on single harmonics and record the time to a fixed relative error; the measured exponents are close to the predictions.

## Remarks

The prediction is derived in the linear regime and then compared with experiments on deeper networks. The source presents it as a prediction of the linear model, not as a theorem about a trained deep network, and leaves the relevance to large-scale systems open.