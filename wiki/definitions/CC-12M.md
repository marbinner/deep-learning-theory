---
type: definition
kind: object
family: dataset
summary: A web-scale dataset of 12.4 million image-text pairs gathered by relaxing the filters of [[Conceptual Captions]], used by [[udandarao2024zero]] as one of its pretraining datasets.
aliases: [CC12M, Conceptual 12M]
axis: data
source: "[[udandarao2024zero]]"
locator: "Section 3.1.1"
modality: [image, text]
synthetic: no
review: draft
---

**CC-12M** (Conceptual 12M) is the web-scale image-text dataset [[udandarao2024zero]] use as one of its pretraining datasets: the source names it among the five pretraining datasets of the study (Section 3.1.1), trains ViT-B-16 and RN50 CLIP models on it alongside [[Conceptual Captions|CC-3M]] (Section 3.1.1, "Models"), and cites the paper that introduces it as [28]. The dataset is introduced by [[changpinyo2021conceptual]]; its own note gives its size as 12,423,374 image-text pairs and its construction as relaxing the filters of Conceptual Captions (Section 2.2 of that note).

```quote
CC-12M [28] and YFCC-15M [123], collected from Flickr, have user-provided metadata.
```

## Remarks

- The source's own sentence groups CC-12M and YFCC-15M together under "collected from Flickr"; the quote block keeps the source's words, and the size and construction are taken from the paper that introduces the dataset, [[changpinyo2021conceptual]].