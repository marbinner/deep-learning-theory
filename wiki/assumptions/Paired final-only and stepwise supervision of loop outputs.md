---
type: assumption
summary: Matched looped backbones are trained in pairs, one with loss only at the final loop and one with added losses at intermediate loops.
axis: objective
source: "[[wu2026shared]]"
locator: "Section 6 and Appendix E.1"
review: draft
---

**Paired final-only and stepwise supervision of loop outputs** is the objective of a matched comparison between two looped backbones that share initialization, data and update budget: the final-only arm scores only the output at loop 8, while the stepwise arm adds the average cross-entropy on the ground-truth intermediate state at loops 1 through 7 to the final-loop loss.

```quote
Final-only training supervises loop 8 and leaves intermediate predictions unconstrained. Stepwise training adds losses for $f_{G}^{t}(s)$ at loops 1–7 to encourage one-hop progression.
```

## Remarks

- The stepwise loss has the final-loop coefficient equal to one and adds the intermediate terms without normalizing the total loss or gradient scale, so the two arms differ in objective and effective gradient scale (Appendix E.1).
- The condition is one condition on the objective because it specifies the two arms of one matched experiment.
