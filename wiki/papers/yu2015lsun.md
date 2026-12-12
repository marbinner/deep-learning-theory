---
type: paper
title: "LSUN: Construction of a Large-scale Image Dataset using Deep Learning with Humans in the Loop"
authors: [Fisher Yu, Ari Seff, Yinda Zhang, Shuran Song, Thomas Funkhouser, Jianxiong Xiao]
year: 2015
venue: "arXiv preprint"
arxiv: "1506.03365"
summary: Introduces LSUN, an image dataset of about one million labeled images in each of 10 scene and 20 object categories, labeled by a pipeline that amplifies crowd-sourced labels with a cascade of classifier iterations.
review: draft
---

## What it shows

- Introduces a partially automated labeling scheme, deep learning with humans in the loop: from a large candidate pool per category, a small subset is labeled by crowd-workers, a classifier is trained on it, and classifier confidence splits the pool into positives, negatives and an unlabeled set that is passed to the next iteration (Sections 2 and 4).
- Introduces the LSUN dataset: about one million labeled images for each of 10 scene categories, selected from the SUN database, and 20 object categories, selected from PASCAL VOC 2012, collected as 10 million scene images and 59 million object images (Sections 1 and 6).
- Reports that the pipeline amplifies human labeling effort by a factor of about 40 on average, and that the precision of the labels is around 90% on average across 11 object categories, measured by expert labeling of 2,000 sampled images (Section 6, Figure 4).
- Reports that AlexNet fine-tuned on PLACES plus LSUN reaches a 22.2% detection error on the 10 PLACES categories against 28.6% with PLACES alone, and that AlexNet and VGG pre-trained on LSUN object categories score higher mAP on PASCAL VOC 2012 than the same networks pre-trained on ImageNet (Section 6, Figures 5 and Table 1).

## Limits

- The dataset labels come from a cascade of partially automated classifier passes, not from all-human annotation; the paper reports label precision around 90% on average and varying across categories, with toys, computer-rendered images, photo collages and human-edited photos as the main sources of error (Section 6).
- The paper states no theorem: its claims about dataset quality and model performance are measurements of its own pipelines and experiments (Section 6).
- The images are collected from Google Images search rather than curated by hand, and the pool keeps duplicates by design (Section 3).
