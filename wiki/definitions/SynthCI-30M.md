---
type: definition
kind: object
family: dataset
summary: A purely synthetic pretraining corpus of 30 million generated image-text pairs with a novel concept distribution, used as the synthetic-data control of the concept-frequency analysis.
axis: data
source: "[[udandarao2024zero]]"
locator: "Section 4.2"
modality: [image, text]
examples: 3e7
synthetic: yes
review: draft
---

**SynthCI-30M** is the synthetic pretraining dataset [[udandarao2024zero]] use for its synthetic-data control: a corpus of 30 million generated image-text pairs, which introduces a novel concept distribution (Section 4.2 of the source), introduced by [[hammoud2024synthclip]]. The source uses its publicly available data and models to test whether the log-linear relation between concept frequency and zero-shot performance holds in a purely synthetic regime; it does.

```quote
The SynthCI-30M dataset [52] introduces a novel concept distribution, generating 30 million synthetic image-text pairs. Utilizing their publicly available data and models, we explore the relationship between concept frequency and model performance in this purely synthetic data regime.
```

## Remarks

- The source names the models of the control only in its table of all tested models (Table 9): a ViT-B-16 CLIP trained on SynthCI-30M; Section 4.2 itself does not state their architectures.
- The dataset is one of the two controlled pretraining sets of the control result [[The log-linear frequency-performance trend survives controls for test-set similarity and synthetic data]].