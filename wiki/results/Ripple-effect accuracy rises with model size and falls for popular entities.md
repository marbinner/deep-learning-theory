---
type: result
summary: "On RippleEdits, ROME's accuracy on the ripple-effect criteria rises with model size, and editing popular entities produces more Logical Generalization errors than editing random entities."
rigor: empirical
provenance: published
source: "[[cohen2024evaluating]]"
locator: "Section 1 and Section 5.2"
assumes: ["[[RippleEdits]]", "[[Rank-one model editing]]", "[[Causal language modeling on natural text]]"]
unreported: [initialization, regime]
architectures: ["[[Transformers]]"]
about: ["[[Editing a fact and its consequences]]"]
review: draft
---

On [[RippleEdits]], the accuracy of [[rank-one model editing|ROME]] on the ripple-effect criteria increases with model size: the source evaluates ROME on GPT-2 Medium and Large, GPT-2 XL, GPT-J, LLaMA and GPT-Neo and finds higher accuracy on the larger models. It also finds that editing frequent or popular entities produces more logical reasoning errors than editing random ones: ROME's Logical Generalization accuracy on GPT-J is 53.8% on the Random subset and 5.5% on the Popular subset. The source notes that a 7B LLaMA with the in-context editing baseline is competitive with the much larger GPT-3, suggesting that simply scaling model size may not be sufficient to fix the drawbacks of current editing methods.

```quote
We use RippleEdits to evaluate three popular editing methods on five recent strong LMs (see §5). We find that, even though current KE methods are effective in modifying a particular fact, they often fail to capture the ripple effects entailed by that fact, and demonstrate poor performance on most of our evaluation criteria. Moreover, analyzing how editing performance varies across model sizes and entity frequencies, we find that (a) larger models handle ripple effects better, and (b) editing frequent entities results in more logical reasoning errors.
```

## Method

The model-size analysis applies ROME to GPT-2 Medium (345M), GPT-2 Large (762M), GPT-2 XL (1.5B), GPT-J (6B), LLaMA (7B) and GPT-Neo and averages accuracy over the three RippleEdits subsets and the six criteria (Figure 6). The entity-frequency comparison uses the Random and Popular subsets of RippleEdits: Random edits sample facts from entities across Wikidata popularity buckets, and Popular edits sample subjects from the 1,000 most viewed Wikipedia pages in at least one month of 2020 to 2022.

## Remarks

This is an empirical relation across the models and subsets the source tested, not a scaling law or a condition that predicts when an edit propagates. The RippleEdits subsets differ in the nature of the edit as well as the popularity of the entities: Recent edits inject real new facts, while Random and Popular edits replace an object with another object of the same relation, mostly counterfactual. The source's association between entity popularity and logical errors is therefore an observation about these subsets.
