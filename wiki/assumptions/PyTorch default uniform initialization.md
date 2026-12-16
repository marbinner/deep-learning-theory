---
type: assumption
summary: "The two-layer network is initialized from a uniform distribution as in PyTorch's default initialization, whose bounds and scale the source does not state."
axis: initialization
source: "[[qiu2024complexity]]"
locator: "Appendix C.1, Model and Default Hyper-Parameters"
models: ["[[Two-layer network]]"]
review: draft
---

The weights of the two-layer network are initialized from a uniform distribution as in PyTorch's default initialization. The source does not state the bounds or scale of this uniform distribution.

```quote
Neural networks were initialized using a uniform distribution (as by the default setting of pytorch).
```

## Remarks

- The source gives this as the default for all Boolean experiments; the exact distribution and scale remain unspecified.
