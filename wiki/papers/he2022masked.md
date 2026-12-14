---
type: paper
title: "Masked Autoencoders Are Scalable Vision Learners"
authors:
  - "Kaiming He"
  - "Xinlei Chen"
  - "Saining Xie"
  - "Yanghao Li"
  - "Piotr Dollár"
  - "Ross Girshick"
year: 2022
venue: "2022 IEEE/CVF Conference on Computer Vision and Pattern Recognition (CVPR), pp. 15979-15988"
arxiv: "2111.06377"
doi: 10.1109/cvpr52688.2022.01553
aliases: ["MAE paper", "Masked Autoencoders Are Scalable Vision Learners"]
summary: "Introduces the masked autoencoder for vision: a ViT encoder sees only the visible patches and a lightweight decoder reconstructs the masked pixels, making a 75% masking ratio viable; the ViT-Huge model reaches 87.8% top-1 on ImageNet-1K."
review: draft
---

## What it shows

- Introduces MAE, a masked autoencoder for visual representation learning: random patches of the input image are masked (removed), a ViT encoder operates only on the visible subset without mask tokens, and a lightweight decoder reconstructs the original pixels at the masked positions with a mean squared error computed only on the masked patches (Sections 1, 3).
- Finds that a high masking ratio is what makes the task nontrivial: a ratio of 75% works well for both fine-tuning and linear probing, where BERT's typical ratio is 15% and previous vision methods use 20% to 50% (Section 4.1, Figure 5).
- Finds that removing the mask tokens from the encoder improves linear probing by 14% over an encoder that uses them, and cuts the pre-training computation by 3.3× in FLOPs, giving a 2.8× wall-clock speedup on ViT-L and 3.5–4.1× on ViT-H (Section 4.1, Tables 1 and 2).
- Pre-trains on the ImageNet-1K training set and reports that the vanilla ViT-Huge model reaches 86.9% top-1 on ImageNet-1K fine-tuned at 224 pixels and 87.8% at 448 pixels, the 87.8% the paper states as the best accuracy among methods that use only ImageNet-1K data (its abstract and Section 4.2); the MAE models of Table 3 reconstruct normalized pixels and are pre-trained for 1600 epochs.
- States the encoder architecture in Appendix A.1: the standard ViT of a stack of Transformer blocks, each with a multi-head self-attention block and an MLP block, both with LayerNorm, the encoder ending with LayerNorm, sine-cosine positional embeddings added to the encoder and decoder inputs, no relative position bias and no layer scaling, and an auxiliary dummy token appended to the encoder input to serve as the class token for downstream training.
- Gives the pre-training setting of the ablations in Appendix A.1, Table 8: AdamW with base learning rate 1.5e-4, weight decay 0.05, momentum parameters $0.9$ and $0.95$ for the first and second moments, batch size 4096, cosine decay with 40 warmup epochs, and RandomResizedCrop augmentation, with xavier_uniform initialization of the Transformer blocks and the linear learning-rate scaling rule.
- Compares reconstruction targets (Section 4.1, Table 1d): pixels with per-patch normalization improve fine-tuning and linear probing over unnormalized pixels (85.4/73.9 vs 84.9/73.5), and predicting dVAE tokens as in BEiT improves fine-tuning by 0.4% over unnormalized pixels but has no advantage over normalized pixels and lowers linear probing.
- Reports that MAE pre-training transfers better than supervised pre-training on COCO object detection and segmentation and on ADE20K semantic segmentation, with the gain growing with model size, and that linear-probing accuracy and fine-tuning accuracy are largely uncorrelated (Sections 4.3, 5, Tables 4–7).

## Limits

- The paper was posted on arXiv as a tech report (its comment field says "Tech report", and the arXiv record names no venue); it was published at CVPR 2022, which the DOI 10.1109/cvpr52688.2022.01553 records. The note records the published version.
- The paper gives the ViT-Huge parameter count only as "632 M" in the linear-probing table of Appendix B; the main text reports no parameter count for the huge size.
- The paper does not name the activation function of the MLP blocks, the number of pre-training tokens, or a training precision; the pre-training recipe of Table 8 is the default setting used for the ablations on ViT-L, and the huge-size results of Table 3 use normalized-pixel targets and 1600 epochs.
