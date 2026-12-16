---
type: result
summary: "Concepts with no detected pretraining example have the lowest average zero-shot accuracy of any frequency bin, far below the most frequent concepts, in ten CLIP models over four pretraining datasets."
rigor: empirical
provenance: published
source: "[[udandarao2024zero]]"
locator: "Appendix J, Table 6 and Figure 25"
assumes: ["[[Conceptual Captions]]", "[[CC-12M]]", "[[YFCC-15M]]", "[[LAION-400M]]"]
unreported: [initialization, objective, algorithm, regime]
shows: ["[[Concept frequency and performance]]"]
architectures: ["[[Convolutional networks]]", "[[Transformers]]"]
review: draft
---

For the ten CLIP models of the ResNet and vision-transformer families trained on [[Conceptual Captions]], [[CC-12M]], [[YFCC-15M]] and [[LAION-400M]], the average zero-shot classification accuracy of the concepts with no detected pretraining example is the lowest of every frequency bin and far below that of the most frequent concepts: for example 5.10 against 44.30 for CC-3M/RN50, and 60.44 against 76.65 for LAION-400M/ViT-L-14. Including these concepts in the main plots leaves the log-linear trend intact, with the zero-frequency concepts making up 60–70% of the leftmost frequency bin.

```quote
We note that average performance for the $0$-frequency concepts is significantly lower than other non-zero frequency concepts, especially when compared to very high-frequency concepts. This justifies our main claim that exponentially more data is needed per concept to improve performance linearly.
```

## Method

The source excludes zero-frequency concepts from its main plots because its frequency estimates are noisy and have low recall; to check the effect of this exclusion it re-plots the main classification results with the zero-frequency concepts included, and reports the average accuracy per frequency bin in a table over ten models and four pretraining datasets (Appendix J of the source).

## Remarks

- A zero count is an estimate, not a proof of absence: the tagger may have missed the concept, so the note of the source reads the low accuracy as consistent with the log-linear trend rather than as a separate effect.