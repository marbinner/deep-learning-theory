---
type: paper
title: "SAM 2: Segment Anything in Images and Videos"
authors: [Nikhila Ravi, Valentin Gabeur, Yuan-Ting Hu, Ronghang Hu, Chaitanya Ryali, Tengyu Ma, Haitham Khedr, Roman Rädle, Chloe Rolland, Laura Gustafson, Eric Mintun, Junting Pan, Kalyan Vasudev Alwala, Nicolas Carion, Chao-Yuan Wu, Ross Girshick, Piotr Dollár, Christoph Feichtenhofer]
year: 2025
venue: "International Conference on Learning Representations (ICLR) 2025"
arxiv: "2408.00714"
doi:
summary: "The technical report of SAM 2, Meta's promptable segmentation foundation model for images and videos: a transformer with streaming memory, and a data engine that collects the SA-V video segmentation dataset."
review: draft
---

## What it shows

- SAM 2 is a promptable visual segmentation foundation model for images and videos, a transformer with streaming memory for real-time video processing.
- The paper builds a data engine that improves model and data through user interaction and collects SA-V, the largest video segmentation dataset to date.
- In video segmentation, SAM 2 gets better accuracy with more than 3x fewer interactions than prior approaches (Section 6.1); in image segmentation, SAM 2 trained only on SA-1B with the Hiera-B+ encoder is more accurate (58.9 against 58.1 mIoU with one click) and 6x faster than SAM (Sections 6.3 and F.3), while the larger Hiera-L encoder is 3.4x faster than SAM (ViT-H).

## Limits

The paper is a model report: its claims are the architecture, the data engine and its measurements, not theorems.
