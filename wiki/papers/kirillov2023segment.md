---
type: paper
title: "Segment Anything"
authors: [Alexander Kirillov, Eric Mintun, Nikhila Ravi, Hanzi Mao, Chloe Rolland, Laura Gustafson, Tete Xiao, Spencer Whitehead, Alexander C. Berg, Wan-Yen Lo, Piotr Dollár, Ross Girshick]
year: 2023
venue: "2023 IEEE/CVF International Conference on Computer Vision (ICCV)"
arxiv: "2304.02643"
doi: 10.1109/ICCV51070.2023.00371
summary: Introduces the Segment Anything Model (SAM), a promptable segmentation model trained on SA-1B, 1.1 billion masks on 11 million licensed images, that transfers zero-shot to new image distributions and tasks.
review: draft
---

## What it shows

- Introduces the Segment Anything task and the Segment Anything Model, which produces an object mask from prompts — points, boxes, masks and, as a proof of concept, free-form text (Sections 1 and 3).
- Reports that SAM transfers zero-shot to new image distributions and tasks, with single-point masks that are often only slightly below the manually annotated ground truth on a suite of 23 datasets, and strong results on edge detection, object proposal generation and instance segmentation under prompt engineering (Sections 1 and 7).
- Describes the model as three components: a ViT-H/16 image encoder initialized from an MAE pre-trained checkpoint and adapted with 14×14 windowed attention and four equally-spaced global attention blocks, a prompt encoder that maps sparse and dense prompts to embeddings, and a lightweight two-layer mask decoder that maps the image and prompt embeddings to a mask; the image encoder runs once per image, and given a precomputed image embedding the prompt encoder and the mask decoder together take about 50 ms on CPU (Sections 3 and 7, Appendix A).
- Describes the training: on SA-1B only, with its 1.1 billion automatically generated masks of the final stage of the three-stage data engine on 11 million licensed images, for 90k iterations at a batch of 256 images with AdamW, a linear warmup of 250 iterations and a step-wise decay of the learning rate, initialized from an MAE pre-trained ViT-H and distributed over 256 GPUs (Section 4, Section 7, Appendix A).
- Resolves ambiguity by predicting three masks per ambiguous prompt with the lowest-loss mask trained and an IoU head that ranks them (Sections 3 and Appendix A).

## Limits

- The zero-shot results are measured against baselines the authors chose, and for instance segmentation the paper itself reports that the fully supervised ViTDet detector obtains a higher mask average precision, which it reads as the detector having learned the annotation biases of the training data of COCO and LVIS (Section 7.4).
- The paper gives no parameter count of the released model, and the released checkpoint on Hugging Face states only a rounded size; this wiki counts the tensors of the released weights for the exact number.
- The model card of the repository states that the released checkpoint accepts geometric prompts only: the text encoder of CLIP that the paper describes for free-form text prompts is not part of it.