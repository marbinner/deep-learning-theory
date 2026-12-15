---
type: result
summary: The source reports, citing recent work, that finetuned models use similar mechanisms as their base model or mask capabilities reversibly, and that SAEs trained on a base model transfer to its finetuned versions.
rigor: empirical
provenance: published
source: "[[Lindsey et al. 2024]]"
locator: "Section 4.1, citing Kissane et al."
assumes: []
unreported: [data, target, architecture, initialization, objective, algorithm, regime]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

Recent work, which the source cites and does not itself run, suggests that a finetuned model uses a similar mechanism as the base model it was trained from, or masks underlying capabilities in a way that is easily reversible; and sparse autoencoders trained on a base model largely transfer to its finetuned versions, so that finetuning mostly preserves the representational structure. The source gives these results as the reason it would like methods that isolate and interpret a small set of changes (Section 4.1).

```quote
Several recent results suggest that finetuned models use similar mechanism as the base model from which they were trained , or mask underlying capabilities in a way that is easily reversible . Relatedly, Kissane et al. investigated whether SAEs trained on a base model transfer to finetuned variants, and found that they largely do, suggesting that finetuning mostly preserves representational structure.
```

## Method

The source does not describe the experiments it reports here; it cites them, along with earlier work on the mechanism similarity of finetuned models. The note records the statement as the source makes it: a claim about recent work that the source itself cites and does not run.

## Remarks

- The statement names no model or architecture, and the source does not say which models the cited experiments cover; the parts of the setup stay unreported.
- The source uses this as motivation for the rest of its Section 4, not as its own finding: the hope is that finetuning induces a small set of changes amidst a background of mostly unchanged structure, and the source says it would like methods that can isolate and interpret these changes.
- The comparison of two approaches to the same diff is at [[A crosscoder separates shared and model-specific features of a base model and its finetuned version]].