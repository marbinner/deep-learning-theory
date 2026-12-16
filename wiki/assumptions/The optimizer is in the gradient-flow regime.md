---
type: assumption
summary: The optimizer is in the gradient-flow regime, where the sharpness is below the maximum stable sharpness and training closely follows gradient flow.
axis: regime
source: "[[song2024does]]"
locator: "Definition 3"
review: draft
---

The optimizer is in the gradient-flow (GF) regime: the sharpness is below the maximum stable sharpness (MSS), and training closely follows gradient flow. In this regime the sharpness typically increases and the decrease of the loss is stable.

```quote
We say (S)GD is in the GF regime when the sharpness is below the maximum stable sharpness (MSS), [...] where it closely follows the gradient flow. In the GF regime, the sharpness typically increases (progressive sharpening), and the loss decrease is stable.
```

## Remarks

- The paper contrasts this regime with the edge-of-stability (EoS) regime, where sharpness oscillates around the MSS and the loss decrease is spiky and unstable (Definition 3).
- The condition is a restriction on the regime in which the optimizer runs, not on its update rule: both SGD and full-batch gradient descent can run in it, and [[Gradient alignment with the dominant Hessian subspace disappears under full-batch gradient descent]] compares them there (Section 4).
