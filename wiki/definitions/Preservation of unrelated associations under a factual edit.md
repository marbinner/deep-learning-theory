---
type: definition
kind: property
summary: "An edited model preserves unrelated associations when its predictions about facts not logically related to the edit stay unchanged after the edit."
source: "[[halevy2024flex]]"
locator: "Section 1"
review: draft
---

An edited model **preserves unrelated associations under a factual edit** when its predictions about facts whose objects are not logically related to the edited association remain the same after the edit. In the terminology of [[RippleEdits]], this is **Relation Specificity** for facts about other relations of the subject, together with **Preservation** for other objects of a one-to-many relation; the source also measures it as **specificity**, the extent to which an edit modifies knowledge representations unrelated to the target.

```quote
A principal challenge in model editing is to update a target fact and its logical corollaries without affecting other information that should remain the same. Post-edit models are typically evaluated for specificity Meng et al. (2022a), which measures the extent to which the post-edit model modifies knowledge representations that are unrelated to the one targeted by the edit. However, specificity measurements penalize all unintended edits equally, overlooking the reality that certain alterations are potentially more harmful than others.
```

## Remarks

The source distinguishes specificity from the potentially more harmful alterations it is not designed to catch: bias amplification toward demographic groups, which it measures with [[Seesaw-cf]]. The RippleEdits relation-specificity criterion is narrower: it requires that facts about the edited subject with relations whose objects the edit does not influence are not changed ([[cohen2024evaluating]], Section 3.1).
