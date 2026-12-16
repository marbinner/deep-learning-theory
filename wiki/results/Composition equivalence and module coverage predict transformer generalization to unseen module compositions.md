---
type: result
summary: Direct transformers' apparent generalization to unseen compositions comes largely from shared equivalences; position-wise coverage shifts degrade both model types monotonically, while pairwise shifts mainly hurt the diverse benchmark.
rigor: empirical
provenance: published
source: "[[pruthi2026evaluating]]"
locator: "Sections 4.1–4.3, Figures 2, 4, 5 and 6"
assumes: ["[[Sequential composition task (definition)]]"]
unreported: [initialization]
shows: []
excludes: []
uses: ["[[Composition equivalence (definition)]]"]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Compositional generalization]]"]
review: draft
---

On sequential composition tasks with six synthetic module functions or six random bijections, GPT-2-style transformers trained on 100k samples show sharply different generalization depending on how the train and test splits are built. Direct models trained only on final outputs reach near-perfect accuracy on some splits but drop to exactly 0% on uniform random bijections without identity modules, where no composition equivalence exists, for every composition length from 2 to 6; step-by-step models trained with intermediate outputs remain near-perfect on those conditions. When composition equivalence is varied continuously on the diverse benchmark, direct-model accuracy rises sharply with the degree of shared equivalence classes, and the paper concludes that shared equivalence classes are necessary but not sufficient for direct-model compositional generalization. Position-wise module-coverage shifts, measured by KL divergence between the train and test distributions of module tokens, cause monotone degradation for both direct and step-by-step models across both benchmarks, and composition equivalences accelerate the degradation on the diverse benchmark. For pairwise distribution shifts, the paper reports that both model types degrade on the diverse benchmark, while on the uniform benchmark performance remains robust except at extreme support violations. Fine-tuning Llama3-8B on LiveCodeBench code-output prediction improves substantially when equivalences are leaked into the fine-tuning set and only minimally on held-out non-leaked functions.

```quote
Figure 4(a) shows that accuracy is strongly predicted by the degree of shared equivalences, rising sharply from 0% (no sharing) to roughly 80% (full sharing)—an effect that also holds for fine-tuned Gemma-3-1B models, confirming it is not limited to small GPT-2-style transformers. We observe that performance does not reach 100% even with complete sharing, since some equivalences are approximate for a subset of inputs and some classes have only 4–6 members, making training subsets insufficient for perfect generalization. Figure 4(b) further shows that accuracy is substantially higher for shared classes than non-shared ones, and that even some shared classes have lower performance, especially when class size is small. Together, these results establish that shared equivalence classes are necessary but not sufficient for compositional generalization in direct models.
```

## Method

The controlled experiments use six module functions (sort, concatenate, filter, shift, union, mode) or six random bijections, composition lengths from 2 to 6, and 100k training and 10k test samples per composition with input sequences of length six over a 26-letter vocabulary. Four transformer variants are trained with the nanoGPT architecture (3 layers, 6 heads), direct or step-by-step and with absolute or relative positional embeddings, for 100–200 epochs with cross-entropy until training accuracy reaches 100%. Accuracy is exact-match on unseen input sequences, averaged over five random seeds; composition equivalence classes are built from pairwise output agreement over 1,000 sampled inputs with threshold 0.01, and module-coverage shifts are varied by a sampling bias parameter that changes the position-wise and pairwise KL divergences. The LiveCodeBench study fine-tunes Llama3-8B with LoRA on splits with varying leakage of equivalence classes.

## Remarks

- The empirical result explains inconsistent compositional generalization findings across benchmarks: on uniform random bijections with no equivalences, direct models fail completely, while adding identity tokens or diverse module functions creates equivalences that inflate direct-model accuracy.
- The paper's module-coverage metrics build on the support and diversity conditions of earlier theory (citing compositional support of Wiedemer et al., sufficient data diversity of Ahuja and Mansouri, and connected support of Schug et al. and Redhardt et al.) but measure continuous shifts rather than only support inclusion.
- The controlled benchmarks are synthetic and the main transformers are small; the paper reports similar generalization trends for larger 12-layer, 12-head models in the appendix, and the LiveCodeBench study assumes the base model had no prior training on code-output prediction.
