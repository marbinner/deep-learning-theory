---
type: assumption
summary: Training adds neither weight decay nor data augmentation; no penalty or transformed copy of the inputs is used.
axis: objective
source: "[[chatterjee2020making]]"
locator: "Section 5 and Appendix A"
review: draft
---

The training objective has no weight decay and no data augmentation: the loss is not augmented by a penalty on the parameters, and the training inputs are not replaced or accompanied by augmented copies.

```quote
We turn off augmentation and weight decay to observe memorization in the noisy cases within a reasonable number of steps.
```

## Remarks

- The source also states in Appendix A that it did not use weight decay or random augmentation of the input.
- This is weaker than [[No explicit regularization]], which also excludes dropout; the source does not state whether dropout is used.
