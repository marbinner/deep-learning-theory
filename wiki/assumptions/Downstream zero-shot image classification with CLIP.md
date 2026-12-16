---
type: assumption
axis: [data, target]
summary: "Zero-shot classification of images by CLIP on CIFAR10, CIFAR100, EuroSAT, SVHN or HatefulMemes, using the text prompts and metric of the source."
source: "[[liang2022mind]]"
locator: "Section 5.1"
review: draft
---

The downstream evaluation classifies images without further supervision using CLIP (ViT-B/16) on one of five tasks: coarse-grained classification on CIFAR10 and CIFAR100, fine-grained classification on EuroSAT, and optical character recognition on SVHN and HatefulMemes. The text prompts and the metric of each task are as in Supplementary Table 4 of the source.

```quote
We study whether changing the gap will affect CLIP (ViT-B/16)’s performances on various downstream tasks,
including coarse-grained classification (CIFAR10 and CIFAR100), fine-grained classification (EuroSAT (22)), and optical character recognition (SVHN, HatefulMemes (28)).
Metric and prompt for each task are shown in Supp. Table 4. Here we use the simple method to change the gap by shifting the embeddings introduced in Sec 4.2.
```

## Remarks

- The condition fixes the datasets, the target predictions and the evaluation protocol together; the gap change itself is a separate operation, shifting the embeddings along the gap vector as in Section 4.2 of the source.
- The source names CLIP ViT-B/16 for the zero-shot experiments, whereas the fairness experiment uses CLIP ViT-B/32 (Section 5.2).
