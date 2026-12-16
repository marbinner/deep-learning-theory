---
type: definition
kind: object
family: dataset
summary: LAION-400M deduplicated — exact duplicates, near duplicates and semantically similar samples pruned — the pretraining set the similarity control of the concept-frequency analysis prunes by 50 million samples.
axis: data
source: "[[udandarao2024zero]]"
locator: "Section 4.1 and Appendix G.1"
modality: [image, text]
synthetic: no
review: draft
---

**LAION-200M** is the pretraining dataset [[udandarao2024zero]] use for its sample-similarity control: LAION-400M deduplicated by pruning exact duplicates, near duplicates and semantically similar samples within it (Appendix G.1 of the source). The source gives no size for LAION-200M itself; its control prunes from it the 50 million samples most perceptually similar to the ImageNet validation set, in decreasing order of similarity, and analyses a CLIP ViT-B-32 trained on the remaining 150 million (Section 4.1).

```quote
LAION-200M is a dataset obtained by deduplicating LAION-400M by pruning exact duplicates, near duplicates, and semantically similar samples within LAION-400M [...]. The control pretraining set is created by pruning 50 million highly similar samples from LAION in the order of decreasing perceptual similarity to datapoints in ImageNet-val set. We use the 150M pretraining set for obtaining the concept distribution.
```

## Remarks

- The dataset is described in Appendix G.1 of the source and cited there to the LAION team's deduplication release; the source does not give a separate paper note for it.
- The source gives no size for LAION-200M: the "200M" of its name is the only indication, and `examples` is left out for that reason. The 150-million-sample pruned set, not LAION-200M itself, is what the similarity-control result of [[The log-linear frequency-performance trend survives controls for test-set similarity and synthetic data]] is measured on; the definition names the dataset the control starts from.