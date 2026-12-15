---
type: assumption
summary: In the central flow experiments, the discrete optimizer is first run for 10 to 15 steps and its resulting parameters initialize the optimizer, central flow and stable flow.
axis: initialization
source: "[[cohen2025understanding]]"
locator: "Appendix B.1"
review: draft
---

In each central flow experiment, the discrete optimizer is first run for 10-15 steps, and the resulting parameters are used as the initialization for the discrete optimizer, the central flow and the stable flow.

```quote
In our experiments, we first run the discrete optimizer for 10-15 steps and then use this as an initialization for the discrete optimizer, central flow, and stable flow.
```

## Remarks

- The source says one reason for this warm start is that the effective sharpness is sometimes much larger than 2 at the original initialization and comes below 2 within the first few steps; the central flow is not currently defined when the effective sharpness is greater than 2 (Appendix B.1).
- This condition is the warm-start procedure reported by the source; it does not specify the initialization before those 10-15 steps.
