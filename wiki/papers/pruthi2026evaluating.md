---
type: paper
title: "Evaluating Compositional Generalization in Transformers: The Role of Composition Equivalence and Module Coverage"
authors: [Purva Pruthi, Andrew Yuan, Alexander D'Amour, David Jensen]
year: 2026
venue: "NeurIPS 2026, Evaluations and Datasets Track"
arxiv: "2611.13498"
doi:
summary: "Evaluates transformers on sequential module compositions and shows that apparent direct-model generalization is driven by shared composition equivalences while module-coverage shifts degrade both direct and step-by-step models."
review: draft
---

## What it shows

- Studies task-based compositional generalization for sequential compositions of atomic modules: train and test module sequences have disjoint supports, and models predict the final output directly or step by step with intermediate outputs (Definitions 3.1–3.2).
- Defines composition equivalence between two sequences as inducing the same input-output function on an input subspace, and the degree of shared composition equivalence between train and test as the fraction of test compositions whose equivalence class also occurs in training (Definitions 3.2–3.3).
- Defines position-wise and pairwise module coverage shifts as KL divergences between the train and test distributions of module tokens at each position and of adjacent token pairs (Definition 3.4).
- In GPT-2-style transformers trained on 100k samples with 3 layers and 6 heads, direct models show 70–100% accuracy on some within-k splits and near-zero on others; on uniform random bijections without identity modules, where no composition equivalence exists, direct-model accuracy drops to exactly 0% for every k from 2 to 6, while step-by-step models remain near-perfect across those conditions (Section 4.1, Figure 2).
- On the diverse string-function benchmark at k=6, direct-model accuracy rises from about 0.04 to about 0.70 as shared composition equivalences go from 0% to 100%; the paper states that equivalence classes are necessary but not sufficient for direct-model generalization (Section 4.1, Table 1).
- As position-wise KL divergence increases, compositional generalization degrades monotonically for both direct and step-by-step models across benchmarks, and equivalences accelerate the degradation; pairwise shifts show the same pattern, mainly at extreme support violations on the uniform benchmark (Section 4.2).
- Fine-tuning Llama3-8B on LiveCodeBench code-output prediction improves with equivalence leakage: accuracy improves substantially when equivalences are shared and only minimally on held-out non-leaked functions (Section 4.3, Figure 6).

## Limits

The controlled experiments use six synthetic module functions or six random bijections, small GPT-2-style transformers, and exact-match accuracy on disjoint train-test splits; larger 12-layer models show similar trends in the appendix. The direct and step-by-step models differ in the supervision they receive. Composition equivalence depends on a threshold over a sampled input set, and the LiveCodeBench study assumes the pretrained base model had no training on the code-output prediction task. The paper identifies distributional factors of the splits and does not prove an architecture-level impossibility or a sufficient condition for arbitrary module families.
