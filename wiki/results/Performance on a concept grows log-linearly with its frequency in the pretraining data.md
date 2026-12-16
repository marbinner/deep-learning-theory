---
type: result
summary: "Across 34 multimodal models and five web-crawled pretraining datasets, the zero-shot performance on a concept grows log-linearly with the number of pretraining examples of that concept."
rigor: empirical
provenance: published
source: "[[udandarao2024zero]]"
locator: "Sections 3.1 to 3.2, Figures 2 and 3"
assumes: ["[[Conceptual Captions]]", "[[CC-12M]]", "[[YFCC-15M]]", "[[LAION-400M]]", "[[LAION-Aesthetics]]"]
unreported: [initialization, objective, algorithm, regime]
shows: ["[[Concept frequency and performance]]"]
architectures: ["[[Convolutional networks]]", "[[Transformers]]"]
review: draft
---

For the 10 CLIP models of the ResNet and vision-transformer families trained on [[Conceptual Captions]], [[CC-12M]], [[YFCC-15M]] and [[LAION-400M]], and for the 24 text-to-image models trained on [[LAION-Aesthetics]], the zero-shot performance on a concept — mean classification accuracy over 17 datasets, Recall@10 over two retrieval datasets, and aesthetic and alignment scores over eight generation datasets — grows log-linearly with the number of pretraining examples of that concept. The relation holds across all 16 plots of the study, which vary the model type, the task, the architecture and parameter count, the pretraining dataset, the evaluation metric, the prompting strategy, and whether the frequency is counted in images or in captions; the plots that mark significance report a Pearson correlation significant at $p<0.05$ with a two-tailed t-test (Figures 2, 8–10, 18, 19). The frequency axis is log-scaled and the performance is averaged within frequency bins.

```quote
Key Finding: Log-linear scaling between concept frequency and zero-shot performance. Across all the 16 different plots, we observe a clear log-linear relationship between pretraining concept frequency and zero-shot performance. These plots vary in (i) model type (discriminative vs. generative), (ii) task (classification vs. retrieval), (iii) model architecture and parameter count, (iv) pretraining dataset (curation methods and scales), (v) evaluation metrics, (vi) prompting strategies, and (vii) concept frequencies isolated only from image or text caption [...] The observed log-linear scaling trend persists across all seven presented dimensions.
```

## Method

The source estimates the frequency of each concept in a pretraining dataset independently in its images, tagged with RAM++, and in its text captions, and matches the two counts; the concept list comes from the class categories of the classification datasets, the objects of the captions for retrieval, and the objects of the prompts for generation (Section 2 of the source). Performance is binned along the log-scaled frequency axis, bins with few concepts are removed by interquartile-range removal, and each line reports a Pearson correlation with a two-tailed t-test. Zero-frequency concepts are excluded from the main plots because the frequency estimates are noisy; see [[Concepts with no pretraining examples perform worst]].

## Remarks

- The trend is a fit over the measured range of frequencies, not a law: the relation dips at the very highest frequencies, which the source attributes to ambiguous and broad concepts (Appendix L of the source), and no theoretical explanation is offered (Appendix R).
- The source reads the log-linear fit as exponential sample inefficiency: a constant gain in performance costs a multiplicative factor in data.