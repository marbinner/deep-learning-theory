---
type: assumption
summary: The activation is odd and its first, second and third derivatives are bounded.
axis: architecture
source: "[[hu2022universality]]"
locator: "Assumption (A.6)"
review: draft
---

The activation $\varphi$ of the model is an odd function, so that its value at an argument and at the negative of that argument are opposite, and its first, second and third derivatives exist and are bounded on the whole line.

```quote
The activation function $\sigma(\cdot)$ is an odd function, with bounded first, second, and third derivatives.
```

## Remarks

- Oddness makes the mean of the activation at a Gaussian argument zero, so the constant part of the [[Gaussian surrogate model]] vanishes.
- The source calls the oddness a limitation of its proof, not of the phenomenon: it reports that the equivalence is expected for general activations, such as the rectifier, which is not odd, and it does not prove the general case.
- The source writes the activation as `\sigma`; this note writes $\varphi$, as the [[Notation]] does.
