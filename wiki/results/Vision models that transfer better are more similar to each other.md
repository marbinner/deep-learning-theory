---
type: result
summary: Among 78 vision models trained on different architectures, objectives and datasets, the models with better transfer performance on VTAB are more similar to each other than the models with weaker performance.
rigor: empirical
provenance: published
source: "[[huh2024platonic]]"
locator: "Section 2.2, Figure 2"
shows: ["[[Representational similarity]]"]
architectures: ["[[Transformers]]", "[[Convolutional networks]]"]
unreported: [data, target, initialization, algorithm, regime]
review: draft
---

Competent vision models represent data in similar ways, while weak models are each different: among $78$ vision models trained with varying architectures, training objectives and datasets, the models with better average transfer performance on the Visual Task Adaptation Benchmark (VTAB) have more similar representations to each other, as measured by mutual nearest-neighbour alignment of the representations on Places-365, than the models with weaker performance. The source reads this as "all strong models are alike, each weak model is weak in its own way".

```quote
The results indicate that models with high transfer performance form a tightly clustered set of representations, while models with weak performance have more variable representations.
```

## Method

The $78$ vision models are trained with varying architectures, training objectives and datasets (detailed in the source's Section C.1). Each model's representation is compared with every other's on the Places-365 validation images through the mutual nearest-neighbour metric, and the models are binned by their average transfer performance on VTAB; the alignment within each bin is averaged, with error bars over models in the bin. A second panel embeds the models into two dimensions with UMAP over the distance minus the logarithm of the alignment.

## Remarks

- The measurement correlates competence with similarity across models of many architectures; it does not establish that training toward transfer performance causes the similarity. The source reports the architectures of the suite — ViT models and ResNet models (Section C.1) — and their training objectives (classification, masked autoencoding, and contrastive learning, including the Alignment and Uniformity loss), but not the training data, target, initialization, algorithm or size of each model, so those parts are listed as unreported and are not conditions here.
- The alignment is computed on images of Places-365, which is not the training data of every model in the suite.