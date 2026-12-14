---
type: definition
kind: object
family: dataset
summary: "A benchmark of dataset design for image-text pretraining, built around a candidate pool of 12.8 billion image-text pairs from Common Crawl, with fixed CLIP training and 38 evaluation tasks."
axis: data
source: "[[gadre2023datacomp]]"
locator: "Abstract; Sections 1, 3.1-3.5 and 5.1; Appendix S"
modality: [image, text]
task: "the caption paired with an image, by contrastive training of an image encoder and a text encoder"
examples: 12.8e9
classes:
input-size:
synthetic: no
review: draft
---

**DataComp** is a benchmark for dataset design in image-text pretraining: it fixes the training code and the computational budget and has participants propose training sets, either by filtering a fixed candidate pool, CommonPool, or by bringing their own data that does not overlap with the evaluation testbed, and then scores the model trained on each proposed set on 38 image classification and retrieval tasks ([[gadre2023datacomp]], Abstract and Section 3). CommonPool holds 12.8 billion image-text pairs collected from Common Crawl and is released as an index of image URL-text pairs under a CC-BY-4.0 license, after filtering of unsafe content, deduplication against the evaluation sets and blurring of faces (Section 3.2). The benchmark runs at four compute scales, small, medium, large and xlarge, whose pools and numbers of samples seen grow by a factor of ten at each step, from 12.8 million to 12.8 billion samples, and it trains a CLIP model with a contrastive objective on each proposed set (Section 3.1, Table 2 and Section 3.4). The best baseline of the filtering track, DataComp-1B, holds 1.4 billion pairs and trains a [[CLIP ViT-L-14]] to 79.2% zero-shot accuracy on ImageNet (Section 5.1).

```quote
Our first and central contribution is DataComp, a new benchmark for multimodal dataset design. DataComp flips the traditional benchmarking paradigm in machine learning where the dataset is fixed and researchers propose new training algorithms. Instead, we hold the entire training code and computational budget constant so that participants innovate by proposing new training sets. [...] To facilitate the filtering track, our second contribution is CommonPool, a dataset of 12.8B image-text pairs collected from Common Crawl and currently the largest public image-text dataset.
```

## Remarks

- The entry is the benchmark as a whole, and `examples` gives the size of its largest candidate pool, CommonPool, which the paper states as 12.8B pairs. The four scales use pools of 12.8M, 128M, 1.28B and 12.8B pairs (Section 3.1 and Table 2), and the released DataComp-1B baseline holds 1.4B pairs (Section 5.1); the note keeps these numbers here rather than in the property, which takes one number.
- Each instance is a pair of an image URL and the alt-text of the page the image appeared on, so `modality` names both modalities and the text of a pair is its target under the contrastive objective (Appendix S, Q5 and Q9).
- The pool carries no category labels, so `classes` is empty; the paper notes that the caption of a pair can be considered a soft, noisy label (Appendix S, Q9).
- `input-size` is left empty because the released data is an index of URLs to images of varying size: images are resized so that their largest dimension is at most 512 pixels at download, and training uses a resolution of 224 by 224 pixels (Appendix H and Appendix I).
- The pairs are collected from Common Crawl and not generated, so `synthetic: no`.
- The evaluation suite has 38 image classification and retrieval tasks, with three further test sets held back for a year to guard against overfitting (Section 3 and Section 3.5). DataComp for Language Models is a separate benchmark with its own paper and corpus ([[DCLM]]).
