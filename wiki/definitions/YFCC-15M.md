---
type: definition
kind: object
family: dataset
summary: A Flickr-metadata image-text dataset of 15 million pairs, one of the four pretraining datasets of the CLIP models of [[udandarao2024zero]]'s concept-frequency analysis.
axis: data
source: "[[udandarao2024zero]]"
locator: "Section 3.1.1"
modality: [image, text]
synthetic: no
review: draft
---

**YFCC-15M** is the Flickr image-text dataset [[udandarao2024zero]] use as one of its pretraining datasets: the source describes it as "collected from Flickr" with "user-provided metadata" (Section 3.1.1), and trains ViT-B-16, RN50 and RN101 CLIP models on it (Section 3.1.1, "Models"). The dataset is a subset of [[YFCC100M]], which [[udandarao2024zero]] cites as [123]; the source gives no further description of it beyond its name, its size and its Flickr provenance.

```quote
CC-12M [28] and YFCC-15M [123], collected from Flickr, have user-provided metadata.
```

## Remarks

- The source gives no size for YFCC-15M in this passage; the number in its name is the only indication, and `examples` is left out for that reason.
- The source's own sentence groups CC-12M and YFCC-15M together under "collected from Flickr, have user-provided metadata"; the definition quotes only what the source states of YFCC-15M here, and the CC-12M definition does not repeat the grouping.