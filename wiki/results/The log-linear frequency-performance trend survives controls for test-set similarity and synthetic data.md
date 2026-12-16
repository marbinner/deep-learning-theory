---
type: result
summary: "The log-linear relation between concept frequency and zero-shot performance survives removing the 50 million pretraining samples most similar to the test set, and holds for models pretrained on the purely synthetic SynthCI-30M corpus."
rigor: empirical
provenance: published
source: "[[udandarao2024zero]]"
locator: "Sections 4.1 and 4.2, Figure 4"
assumes: ["[[LAION-200M]]", "[[SynthCI-30M]]"]
unreported: [initialization, objective, algorithm, regime]
shows: ["[[Concept frequency and performance]]"]
architectures: ["[[Transformers]]"]
review: draft
---

For a CLIP ViT-B-32 model trained on LAION-200M — LAION-400M deduplicated — with the 50 million samples most similar to the ImageNet validation set pruned away, leaving the 150 million samples the analysis runs on, the log-linear relation between the frequency of a test-set concept in the pretraining data and the model's zero-shot performance persists, despite a substantial drop in absolute performance; and for models pretrained on the purely synthetic SynthCI-30M corpus of 30 million generated image-text pairs, the same log-linear relation holds.

```quote
Key Finding: Concept Frequency is still Predictive of Performance. We repeat our analysis on models trained with this controlled pretraining dataset with 150M samples, and report results on the same downstream classification and retrieval datasets, in Fig. 4 (left). Despite removing the most similar samples between pretraining and test sets, we still consistently observe a clear log-linear relationship between pretraining frequency of test set concepts and zero-shot model performance.
```

## Method

The source runs two controls (Section 4 of the source). For the first, it verifies that a CLIP ViT-B-32 trained on LAION-200M shows the same log-linear trend, then prunes the 50 million samples most perceptually similar to ImageNet-val from the pretraining set, a procedure that reproduces the similarity effect of Mayilvahanan et al., and repeats the analysis on the remaining 150 million samples. For the second, it uses the public SynthCI-30M data and models, a corpus the source describes as introducing a novel concept distribution in a purely synthetic data regime.

## Remarks

- The controls account for two confounds the source names — samples similar to the test set, and the real-world concept distribution — but they do not vary a concept's frequency within one dataset, so the relation remains an association across concepts.