---
type: result
summary: "On RippleEdits, ROME and MEMIT modify the edited fact but score low on the six ripple-effect criteria, with average accuracy 38 to 66 across models."
rigor: empirical
provenance: published
source: "[[cohen2024evaluating]]"
locator: "Section 5.2 and Tables 3 to 5"
assumes: ["[[RippleEdits]]", "[[Rank-one model editing]]", "[[MEMIT]]", "[[Causal language modeling on natural text]]"]
unreported: [initialization, regime]
architectures: ["[[Transformers]]"]
excludes: ["[[Preservation of unrelated associations under a factual edit]]", "[[Propagation of a factual edit to entailed predictions]]"]
about: ["[[Editing a fact and its consequences]]"]
review: draft
---

On [[RippleEdits]], [[rank-one model editing|ROME]] and [[MEMIT]] modify the single edited fact but fail many queries about its [[ripple effect of a factual edit|ripple effect]]. The source reports average accuracy of 38 to 66 across the models and subsets (Tables 3 to 5). Subject Aliasing is consistently high, at least 86.8% across all settings, while Logical Generalization, Compositionality I and II, Preservation and Relation Specificity are much lower and vary widely: Logical Generalization for ROME on GPT-J is 53.8% on the Random subset and 5.5% on the Popular subset, and on the Random subset Preservation falls to 9.9% for ROME on GPT-2 and 15.2% for ROME on GPT-J. The source reports that changes are mostly applied at the surface of the edited fact without propagating to related facts, and that a simple in-context editing baseline scores higher overall than ROME, MEMIT and MEND.

```quote
Considering the average scores across all subsets, we observe that existing editing methods struggle to handle the ripple effect induced by editing facts, with low average accuracy of $38-66$ across all models.
This suggests that, while KE methods demonstrate high capability in making local updates to the model’s knowledge, these changes are mostly applied at a surface-level without propagating to other related facts.
[...] Next, comparing results across evaluation criteria shows that some ripple effects are handled better than others. For example, while Subject Aliasing accuracy is consistently high ($\geq 86.8$ across all settings), the accuracy on other criteria is generally lower and varies greatly between models, methods, and edits (e.g., Logical Generalization accuracy for ROME on GPT-J is $53.8$ on the Random subset, compared to only $5.5$ on the Popular subset).
```

## Method

An edit is included in the evaluation only when the unedited model answers the test queries correctly and the edited model answers the edit prompt with the new object. For each criterion the paper averages accuracy over the test queries of an edit and then over edits, using a maximum of 20 generated tokens per query. It evaluates MEND, ROME and MEMIT on GPT-2, GPT-J, GPT-Neo and LLaMA, and an in-context editing baseline on GPT-Neo, LLaMA and GPT-3; this note reports ROME and MEMIT, whose values are in Tables 3 to 5. The RippleEdits test queries cover Logical Generalization, Compositionality I and II, Subject Aliasing, Preservation and Relation Specificity.

## Remarks

The result is for single edits from the RippleEdits benchmark, within two hops of the edited fact, and does not test facts distant from the edit or sequences of edits. The source reports that even the best in-context baseline leaves ample room for improvement and does not give a condition that predicts which ripple effects are captured.
