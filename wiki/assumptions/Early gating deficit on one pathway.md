---
type: assumption
summary: One pathway of a multi-pathway network receives no gradient updates over the deficit window, so its weights stay at their initial values while the other pathway trains.
axis: trajectory
source: "[[kleinman2024critical]]"
locator: "Section 3.2 and Appendix A.1"
models: []
architectures: []
review: draft
---

In a network with several pathways from the input to the output, a **gating deficit** to one pathway over a window of epochs is the training in which no gradient update is applied to the weights of that pathway during the window: its parameters stay at their values at the start of the window while the other pathways train. The source implements it by detaching the output of the deprived pathway from the gradient during the window, which is equivalent to withholding the gradient from it, and shifts the target by the constant output of the deprived pathway so that the remaining pathway learns only the unexplained part of the output.

```quote
we introduce deprivation deficits during different windows of training where we temporarily prevent learning (parameter updates) in a deprived pathway. This deficit can also be interpreted as blocking input information from being processed by the deprived pathway (see Appendix A.1 for details), and so we refer to the deficit as a gating deficit.
```

## Remarks

- The condition is about the run, not the setup: it can hold over any window of epochs, and what matters for the critical-period results of [[kleinman2024critical]] is whether the window falls early in training, before the features are learned, or late.
- The source also reads the deficit as blocking the input information of the pathway (Appendix A.1), which is the biological analogy of an occluded eye; the two readings give the same dynamics for the deprived pathway.