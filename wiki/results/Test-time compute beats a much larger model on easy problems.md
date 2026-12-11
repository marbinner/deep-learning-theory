---
type: result
summary: "In a FLOPs-matched comparison on MATH, the compute-optimal use of test-time compute with PaLM 2-S* generally beats a model about 14 times larger on the easier problems, while pretraining is often better on the harder ones."
rigor: empirical
provenance: published
source: "[[snell2024scaling]]"
locator: "Abstract; Section 7, Figure 9"
assumes: ["[[Pass-fail problems]]", "[[Test-time compute allocation]]"]
unreported: [initialization, objective]
architectures: ["[[Transformers]]"]
about: ["[[Test-time compute scaling]]"]
review: draft
---

On MATH, with test-time compute allocated as in the [[test-time compute allocation]], a PaLM 2-S* model is compared with a model of about 14 times more parameters under the same total number of FLOPs. On the easy and intermediate problems, and at a low ratio of inference tokens to pretraining tokens, the smaller model with test-time compute is generally more accurate than the larger model sampled greedily; on the harder problems, difficulty bins 4 and 5, and at a high ratio of inference to pretraining tokens, pretraining is often the more effective use of the FLOPs. The paper reports that on the hardest problems it observes very little benefit from spending more test-time compute.

```quote
Additionally, in a FLOPs-matched evaluation, we find that on problems where a smaller base model attains somewhat non-trivial success rates, test-time compute can be used to outperform a 14$\times$ larger model.
```

## Method

Pretraining FLOPs are approximated as six times the number of parameters times the number of pretraining tokens, and inference FLOPs as twice the number of parameters times the number of generated tokens, so that a model with fourteen times more parameters costs fourteen times more for the same tokens (Section 7). The test-time compute of the smaller model is scaled until its total matches the larger model's, which depends on the paper's ratio `R` of inference to pretraining tokens; the comparison is drawn for `R` of 0.16, 0.79 and 22, on each of five difficulty bins, separately for revisions and for search (Section 7).

## Remarks

- The comparison scales the parameters of the larger model and holds its pretraining data fixed; the paper says the compute-optimal scaling of both parameters and data is left to future work (Section 7).
- The paper reports the result per difficulty bin rather than as one number, and the conclusion changes between bins; the abstract states it for problems on which the smaller model already attains a non-trivial success rate (Abstract, Section 7).
- The exchange rate depends on the inference load of the deployment, so the same two models can favour one side or the other in different settings (Section 7).
- The larger model is compared at greedy sampling and the smaller one with the compute-optimal allocation, which is the comparison the paper sets out to make; it is not a comparison of training methods at equal data.
