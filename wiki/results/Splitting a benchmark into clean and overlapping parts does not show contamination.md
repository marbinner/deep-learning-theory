---
type: result
summary: When benchmark items are sorted into clean and overlapping categories by n-gram overlap, a model whose scores contamination raised does not score better on the overlapping category, so the split does not reveal the contamination.
rigor: empirical
provenance: published
source: "[[jiang2024investigating]]"
locator: "Section 4.5, Table 5"
assumes: ["[[Evaluation datasets of released benchmarks]]", "[[Pre-training from scratch on a subsampled Pile corpus]]"]
unreported: [target, regime]
architectures: ["[[Transformers]]"]
shows: ["[[Benchmark contamination]]"]
review: draft
---

GPT-2-small models pre-trained on the clean corpus and on the ground-truth-contaminated corpus were evaluated on CNN/DailyMail and on SQuAD split into four categories — Clean, Not Clean, Not Dirty, Dirty — by Llama 2's contamination definition, with the clean/dirty thresholds set high so that each category holds a portion of the data comparable to Llama 2's split. The four categories score within about a point and a half of each other on SQuAD for both models; on CNN/DailyMail the ROUGE scores of the four categories are within 0.05 of each other: for the contaminated model on SQuAD, F1 is 9.92 (Clean), 11.39 (Not Clean), 11.37 (Not Dirty) and 10.21 (Dirty), the Clean category the lowest; for the original model, 9.09, 9.61, 9.59 and 9.24. There is no indication that the dirty category outperforms the others, although the same model's overall scores are raised by the contamination, which the paper reads as showing that such categorical evaluations are insufficient to conclude that a model is immune to contamination.

```quote
Table 5 shows that the performance for the four categories is similar to each other. Even though the "clean" category under ground-truth contamination exhibited marginally lower results compared to the other categories, there was no clear indication that the "dirty" category outperformed the non-dirty categories. The fact from the previous experiments that the performance of the evaluated models can be boosted by contamination shows that these models are not immune to contamination in the pre-training corpus.
```

## Method

The split follows Llama 2's definition, with n-gram value 15 and thresholds 0.85/0.75 for CNN and 9 and 0.9/0.7 for SQuAD, chosen high so that each category holds a portion of the data comparable to Llama 2's split (Table 5 of the source). Both the original and the ground-truth-contaminated GPT-2-small models are evaluated on the categories separately.

## Remarks

- The paper says the number of samples in each category is very sensitive to the chosen thresholds.
- The paper does not test other definitions of contamination for this split.
