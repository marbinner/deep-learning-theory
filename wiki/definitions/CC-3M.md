---
type: definition
kind: object
family: dataset
summary: The Conceptual Captions image-caption dataset used as a pretraining dataset of the CLIP models of the Let It Wag! evaluation.
axis: data
source: "[[udandarao2024zero]]"
locator: "Section 3.1.1; Appendix O, Table 9"
modality: [image, text]
synthetic: no
review: draft
---

**CC-3M** is the Conceptual Captions dataset of image-caption pairs used as a pretraining dataset of the CLIP models of the Let It Wag! evaluation ([[udandarao2024zero]], Section 3.1.1 and Appendix O, Table 9). The source notes that it was originally intended for training image captioning models, explicitly has no real-world entities or proper nouns present, and is cleaned to have common nouns in its captions (Section 3.1.1).

```quote
Note on Pretraining Dataset Diversity. Each analyzed pretraining dataset significantly differs in data collection, filtering, and cleaning operations. CC-3M [115], originally intended to be used for training image captioning models, explicitly has no real-world entities or proper nouns present, and is cleaned only to have common nouns in its captions.
```
