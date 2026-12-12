---
type: result
summary: In a fine-tuned V-MoE-H model, the experts of deeper layers specialize in discriminating between small sets of ImageNet classes — the tokens routed through them — while earlier layers may focus on aspects common to all classes.
rigor: empirical
provenance: published
source: "[[riquelme2021scaling]]"
locator: "Section 5, Figure 14"
architectures: ["[[Transformers]]"]
unreported: [data, target, initialization, objective, algorithm, regime]
about: ["[[Expressivity of mixture of experts]]"]
review: draft
---

In a fine-tuned V-MoE-H Every-2 model, the experts of the deeper mixture-of-experts layers specialize in discriminating between small sets of ImageNet classes — the classes whose tokens are primarily routed through the expert; the source reports similar patterns in the upstream model without fine-tuning. In earlier layers this specialization does not appear: the experts may instead focus on aspects common to all classes, such as background, basic shapes and colours, with correlations to patch location.

```quote
Experts specialize in discriminating between small sets of classes (those primarily routed through the expert).
In earlier MoE layers we do not observe this. Experts may instead focus on aspects common to all classes (background, basic shapes, colours) - for example, Figure 37 (Appendix E) shows correlations with patch location in earlier layers.
```

## Method

The source plots, for each of the four mixture-of-experts layers of a fine-tuned V-MoE-H/14, the average routing weight of the tokens of every ImageNet class on every expert of the layer (Figure 14 of the source), with the experts and the classes ordered differently across the plots; the routing weights come from the trained model, and Figure 36 of its appendix shows the remaining layers.

## Remarks

- The finding is what the source reports for this model at this scale; it is an observation about trained routing, not a theorem about what the architecture can represent.
- The source does not state how the specialization relates to the class sets: the plot shows the correlation, not that the experts were assigned to the classes by the router.
- The observation is on a single model family (V-MoE-H/14) on ImageNet; the paper does not test language.