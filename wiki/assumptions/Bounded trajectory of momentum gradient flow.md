---
type: assumption
summary: The trajectory of momentum gradient flow stays bounded in parameter space, so its limit exists.
axis: trajectory
source: "[[papazov2024leveraging]]"
locator: "Assumption 1"
review: draft
---

The optimization trajectory of the two factors of the diagonal linear network under [[Momentum gradient flow|momentum gradient flow]] is bounded in parameter space.

```quote
#### Assumption 1 (Boundedness) .

The optimisation trajectory $(u_{t},v_{t})_{t\geq 0}$ of MGF (4) is bounded.
```

## Remarks

- The source notes that boundedness of a second-order gradient flow is not proved for the non-convex diagonal-linear-network loss in general, only under stronger conditions on the loss, and that the assumption holds in all its experiments ([[papazov2024leveraging]], Section 3.2).
- The assumption is what lets the source define the limiting factors and characterize the recovered predictor.
