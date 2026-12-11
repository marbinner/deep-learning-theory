---
type: result
summary: On JFT and ImageNet, V-MoE expert models match or improve the performance of dense ViT models at lower compute, and a 14.7B V-MoE reaches 90.35% on ImageNet after fine-tuning.
rigor: empirical
provenance: published
source: "[[riquelme2021scaling]]"
locator: "Section 3.3, Table 7, Section 3.6"
architectures: ["[[Transformers]]"]
unreported: [data, target, initialization, objective, algorithm, regime]
about: ["[[Expressivity of mixture of experts]]"]
review: draft
---

Expert models provide notable gains across all model sizes for only a mild increase in FLOPs: on JFT, V-MoE-L/16 Every-2 (3.4B parameters, 2.17k ExaFLOPs) reaches precision@1 of 57.65, against 56.68 for the dense ViT-H/14 (656M parameters, 4.27k ExaFLOPs), and V-MoE-H/14 Every-2 (7.2B, 5.79k ExaFLOPs) reaches 60.62. The paper reports that V-MoE models match or improve the performance of dense ViT models at lower cost — its example is V-MoE-L/16 improving upon ViT-H/14 — establishing a new Pareto frontier, and that similar conclusions hold for training time, communication overhead included. Scaling the sparse model further, the 14.7B-parameter V-MoE-15B reaches 90.35% on ImageNet after fine-tuning and 82.78% in the 5-shot setting, at 33.9k ExaFLOPs.

```quote
Expert models provide notable gains across all model sizes, for only a mild increase in FLOPs,
establishing a new Pareto frontier (gray lines). Alternatively, we can match or improve performance
of ViT models at lower cost (e.g. V-MoE-L/16 improves upon ViT-H/14).
Similar conclusions hold for training time, which includes communication overhead of dispatching data across devices.
```

## Method

The source trains the V-MoE models, each a [[Transformers|Vision Transformer]] whose feed-forward layers are replaced by [[Mixture-of-experts layer (definition)|mixture-of-experts layers]], on JFT and evaluates on ImageNet (1-shot, 5-shot, 10-shot and fine-tuning), reporting parameters, JFT precision@1, ImageNet accuracies, training ExaFLOPs and TPUv3-days in Table 7. The dense comparison is the ViT-H/14 of the same training recipe.

## Remarks

- The finding is what the source reports for these models at these budgets; it is not a statement about every sparse or dense architecture.
- The comparison is at the compute and parameter budgets the paper ran; the paper states the gains for those settings (Section 3.3).
- The numbers are training throughput at fixed recipe; the paper does not test whether training finds the expert specialization the expressivity results of [[wang2025expressive]] describe.
- The models are Vision Transformers on image classification; the paper does not test language.
- The 20% training-FLOP saving over dense models is stated for the Batch Prioritized Routing models (Section 4 and Appendix C of the source), not for the main Table 7 models.