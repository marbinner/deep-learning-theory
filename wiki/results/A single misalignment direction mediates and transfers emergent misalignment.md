---
type: result
summary: A mean-diff misalignment direction extracted from a fine-tuned model's activations ablates misaligned behaviour — layer-wise ablation takes it from 11.25% to 0% — and transfer ablation cuts other models' misalignment by 90% and 78%.
rigor: empirical
provenance: published
source: "[[soligo2025convergent]]"
locator: "Sections 3.2, 3.4 and 3.5"
assumes: ["[[Free-form evaluation questions with an LLM judge]]", "[[Low-rank adaptation (definition)]]"]
unreported: [initialization, objective, regime]
architectures: ["[[Transformers]]"]
about: ["[[Emergent misalignment]]"]
review: draft
---

Misaligned behaviour in emergent misalignment is mediated by a linear direction. A "misalignment direction" extracted as the difference in mean residual-stream activations between aligned and misaligned responses of a fine-tuned model (a 9-adapter medical model on Qwen2.5-14B-Instruct) can be used to steer the aligned Qwen-14B model towards up to 50% misaligned responses, and ablating it removes misalignment from the fine-tuned models: layer-wise ablation reduces misalignment from 11.25% to 0%, single-direction ablation from layer 24 reduces it to 1%, and transfer ablation of the direction extracted from the 9-adapter model reduces the misalignment of the all-adapter medical and sport models by 90% and 78% respectively, while ablating a random vector of the same norm makes misalignment fluctuate in either direction by at most 10%. The mean-diff directions of the 9-adapter medical model, the all-adapter medical model and the all-adapter sport model have pairwise cosine similarities above 0.8 in all but 4 layers, so different emergently misaligned fine-tunes converge to similar representations.

```quote
Layer-wise ablation reduces EM from 11.25% to 0%, while single-direction has ablation has a similarly potent effect, reducing EM to 1%. Most notably, we observe strong transferability. As shown in Figure 4, transfer ablation on the all-adapter bad medical advice and extreme sport models reduces their misalignment by 90% and 78% respectively. Model coherence remains above 99% in all cases. As a baseline, we also evaluate each of the misaligned models when ablating a random vector, with the same norm as the layer 24 mean-diff vector, from every layer. We find this has a minimal and noisy effect, causing misalignment to fluctuate in either direct by at most 10%. These results indicate that the identified direction is a strong mediator of misaligned behaviour in all three of the emergently misaligned models.
```

## Method

Empirical. The minimal model organism uses 9 rank-1 LoRA adapters on the MLP down-projections of central layers of Qwen2.5-14B-Instruct, fine-tuned on a bad-medical-advice dataset, which induces 11.3% misalignment with over 99% coherence (Section 2). The misalignment direction is extracted by the mean-diff approach: the difference in mean residual-stream activations between responses judged aligned (alignment score above 70) and misaligned (below 30). [[Low-rank adaptation (definition)|LoRA]] scalars are used to interpret the adapters with logistic regression. Ablation projects the direction out of the residual stream activations at all token positions; steering adds a multiple of the direction.

## Remarks

- The efficacy of a single direction does not preclude a more complex, multi-dimensional representation of misalignment; the paper finds evidence of higher complexity that it does not yet characterise (Section 3.5).
- The cosine similarity between the $B$ vector of the single rank-1 adapter and the mean-diff direction is only 0.04, and the paper offers two explanations for why ablation nonetheless works, finding some evidence for both (Section 3.5).
- The steering and ablation experiments are on Qwen2.5-14B-Instruct model organisms, not on larger or frontier models.