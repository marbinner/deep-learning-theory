---
type: result
summary: Adding task vectors from many fine-tuned models loses accuracy to interference; TIES-Merging trims, elects signs and merges in agreement, and beats task arithmetic by 2.5 points on eleven (IA)3 tasks with a validation set.
rigor: empirical
provenance: published
source: "[[yadav2024ties]]"
locator: "Sections 3, 4 and 6, Table 1"
assumes: ["[[Fine-tuning (definition)]]"]
about: ["[[Task arithmetic and model merging]]"]
uses: ["[[Task vector]]", "[[Task arithmetic (definition)]]"]
models: []
architectures: ["[[Transformers]]"]
unreported: [data, target, initialization, objective, regime]
review: draft
---

Fine-tune one model per task, fully or parameter-efficiently, from the same initialization, and merge the models by adding their [[Task vector|task vectors]] (task arithmetic). The merged model loses accuracy to interference: redundant parameter values that only some tasks change, and sign conflicts where different tasks move the same parameter in opposite directions, shrink the values of the merged model. [[yadav2024ties|TIES-Merging]] removes most of this interference in three steps — trim each vector to its top $k\%$ values by magnitude, elect per parameter the sign with the largest total magnitude, and average only the values agreeing with the elected sign — and beats task arithmetic by 2.5 points on eleven (IA)3 tasks on T0-3B (66.4 against 63.9), with the margin growing as more models are merged; keeping the top 20% of a task vector's values does not degrade its own task, and flipping the signs of the top 20% collapses performance. With an oracle sign vector taken from a multitask model the merged model reaches 72.0% against 73.1% for the multitask model.

```quote
In this paper, we demonstrate that prior merging techniques inadvertently lose valuable information due to two major sources of interference: (a) interference due to redundant parameter values and (b) disagreement on the sign of a given parameter's values across models. [...] Notably, sign conflicts occur even when merging only 2 models from different tasks or when merging multiple models from the same task [...], and the likelihood of a sign conflict increases with the number of models being merged. [...] when merging tasks by using the oracle sign vector, we get a performance of $72\%$ compared to $73.1\%$ for the multitask trained model.
```

## Remarks

- The experiments fine-tune T5, ViT and (IA)3 models on the listed benchmarks; the source does not report a proved link between interference and the accuracy drop — the claim rests on measurements of parameter values (Figures 9 and 10 of the source).
- The trim fraction $k$ and the scaling $s$ are set on validation sets in the main experiments; a fixed recipe with $k = 20\%$ and $s = 1$, chosen from the parameter-efficient setting, is applied to the unseen settings of full fine-tuning on ViT and T5 (Section 5 of the source).
- Sign conflicts are also found between checkpoints of the same task, which the source takes as evidence that overparameterization lets different runs update the same parameters in different directions (Appendix B.4 of the source).