---
type: definition
kind: object
family: dataset
summary: One of the image-text pretraining datasets of the 40 CLIP models of Table 9 in the Let It Wag! evaluation.
axis: data
source: "[[udandarao2024zero]]"
locator: "Appendix O, Table 9"
modality: [image, text]
synthetic: no
review: draft
---

**MetaCLIP-FullCC** is one of the pretraining datasets in Table 9 of [[udandarao2024zero]], cited there to Xu et al. [135], on which the source reports training ViT-B-32, ViT-B-16, ViT-L-14 and ViT-H-14 CLIP models (Appendix O).

```quote
Pretraining Dataset
Model
Num. Parameters (in millions)
ImageNet Acc.
Let It Wag! Acc.
[...]
MetaCLIP-FullCC [135]
ViT-B-32
151.28
67.66
43.84

ViT-B-16
149.62
72.12
49.32

ViT-L-14
427.62
79.17
57.48

ViT-H-14
986.11
80.51
62.59
```
