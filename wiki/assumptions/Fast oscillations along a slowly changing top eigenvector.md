---
type: assumption
summary: In modeling the time-averaged gradient, only the displacement along the top Hessian eigenvector is kept, its oscillations are fast relative to the training dynamics, and the eigenvector changes slowly relative to the displacement.
axis: trajectory
source: "[[cohen2025understanding]]"
locator: "Section 3.2.1"
review: draft
---

In modeling the time-averaged gradient around the time-averaged iterate, only the displacement of the iterate along the top Hessian eigenvector is kept; the displacement along the gradient of the sharpness is ignored. The oscillations of that displacement are assumed to be fast relative to the remaining training dynamics, and the top Hessian eigenvector is assumed to change slowly relative to the displacement, so the time average of the product of displacement and eigenvector factors into the time average of the displacement times the eigenvector.

```quote
However, when modeling the time-averaged gradient, we will only account for the displacement in the $u$ direction. [...] We then take the time average of both sides, averaging over the $x$ oscillations. This reflects an implicit assumption that the $x$ oscillations are happening fast relative to the remaining training dynamics: [...] When time-averaging eq. 9, we assume that the eigenvector $u$ changes slowly relative to the displacement $x$ so that $\E[x_{t}u_{t}]\approx\E[x_{t}]u_{t}$.
```

## Remarks

- The source calls the single-direction displacement a simplification whose success its experiments validate (Section 3.2.1).
- The source writes the parameters as `w` and `\overline{w}`, the displacement as `x`, the eigenvector as `u` and the expectation as `\E`; the wiki states the condition in words.
