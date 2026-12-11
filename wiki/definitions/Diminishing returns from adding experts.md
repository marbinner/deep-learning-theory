---
type: definition
kind: property
summary: "The gain from adding experts to a routed model falls as the model's dense size grows, so that the same number of experts buys less at a larger scale."
source: "[[clark2022unified]]"
locator: "Section 4.2"
review: draft
---

A family of [[Mixture of experts layer|routed models]] shows **diminishing returns from adding experts** when the loss falls as $E$ grows, but the log-log slope of the loss in $E$ is less steep at a larger $p_{\mathrm{act}}$: the same number of experts lowers the loss by less in a larger model. The property is about how the gain changes with scale; a family can have it while the gain is still positive at every size that was measured.

```quote
In Eq. (7), when $c$ is positive, the expert improvement slope $b(N)$ reduces with model size $N$. All three routing techniques considered therefore predict diminishing improvements from routing when increasing scale. However, the scaling of s-base is predicted (and seen) to be substantially better. When designing a new technique, we can fit (7) and predict a better scaling behavior if the fitted $c$ is lower than with other techniques. A clear goal for future work in routing techniques should be to find a method with scaling coefficient $c\approx 0$.
```

## Remarks

- The property is about the shape of the loss surface, not about a mechanism: the source fits a law and reads the sign of its interaction term, and it offers no account of why the return should fall.
- Where the gain reaches zero the property becomes [[Saturation of the benefit of routing]], which is a statement about a model size rather than about a slope.
