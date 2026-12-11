---
type: result
summary: In the two-layer attention-only model analysed, ablating the paths through value composition of two heads changes the loss by little, so virtual attention heads are not needed to account for it.
rigor: empirical
provenance: published
source: "[[elhage2021mathematical]]"
locator: "Term Importance Analysis"
assumes: ["[[Attention-only transformer]]", "[[Next-token prediction on text]]", "[[Training data of Kaplan et al]]"]
uses: ["[[Virtual attention head]]", "[[Attention-head composition]]"]
unreported: [initialization, objective, algorithm]
about: "[[Transformer circuits framework]]"
architectures: ["[[Transformers]]"]
review: draft
---

In the two-layer attention-only model that the source analyses, ablating all paths that pass through value composition of two heads changes the loss by little: the marginal effect of the second-order virtual attention-head terms is small. The source therefore focuses on the direct path and the individual head terms. It adds that this says nothing about query and key composition, which enter the query-key circuits of the heads and are not removed by this ablation.

```quote
As the V-composition results suggested, the second order “virtual attention head” terms have a pretty small marginal effect in this model. (Although they may very well be more important in other — especially larger — models.) [...] We conclude that for understanding two-layer attention only models, we shouldn’t prioritize understanding the second order “virtual attention heads” but instead focus on the direct path (which can only contribute to bigram statistics) and individual attention head terms. [...] We emphasize that this says nothing about Q- and K-Composition; higher order terms in the OV circuit not mattering only rules out V-Composition as important.
```

## Method

Empirical. The same two-layer model as [[Induction heads have copying OV and matching QK circuits in a two-layer model]]. The source runs the model once and saves every attention pattern. It runs it again with the patterns frozen and each head's output replaced by a zero tensor of the same shape, and then repeatedly with each head's output replaced by the value saved for it in the previous pass. The difference in loss between consecutive passes is the marginal effect of the paths of the next order (Term Importance Analysis, which states the algorithm in steps).

## Remarks

- The ablation targets value composition because the attention patterns are frozen; the source notes that variants of the algorithm could isolate query or key composition instead.
- The finding is of this one model, and the source says the terms may matter more in other, especially larger, models.
- The model's optimizer and initialization are not reported, and its training data are reported only by reference to the dataset of Kaplan et al.; the source reports no second model.