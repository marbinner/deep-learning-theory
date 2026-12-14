---
type: paper
title: "Florence-2: Advancing a Unified Representation for a Variety of Vision Tasks"
authors: [Bin Xiao, Haiping Wu, Weijian Xu, Xiyang Dai, Houdong Hu, Yumao Lu, Michael Zeng, Ce Liu, Lu Yuan]
year: 2024
venue: "2024 IEEE/CVF Conference on Computer Vision and Pattern Recognition (CVPR), pp. 4818-4829"
arxiv: "2311.06242"
doi: 10.1109/CVPR52733.2024.00461
summary: "The technical report of Florence-2, Microsoft's sequence-to-sequence vision foundation model trained on FLD-5B, 5.4 billion annotations over 126 million images, for captioning, detection, grounding and segmentation from text prompts."
review: draft
---

## What it shows

- Florence-2 was designed to take text-prompt as task instructions and generate desirable results in text forms, whether captioning, object detection, grounding or segmentation (Abstract).
- FLD-5B, co-developed for training, consists of 5.4 billion comprehensive visual annotations on 126 million images, built by an iterative strategy of automated image annotation and model refinement (Abstract).
- Extensive evaluations on numerous tasks demonstrated Florence-2 to be a strong vision foundation model contender with unprecedented zero-shot and fine-tuning capabilities (Abstract).

## Limits

- The paper gives no release date for the model, no context length, no positional encoding and no parameter count beyond the rounded 232 million and 771 million of Section 6.1 and Table 15.
- The paper states the training of the base models (AdamW with cosine decay, 3 billion effective samples at 384 by 384 pixels and high-resolution tuning); it says nothing of post-training of the released checkpoints, of a reasoning mode, or of distillation.
