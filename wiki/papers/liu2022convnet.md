---
type: paper
title: "A ConvNet for the 2020s"
authors: [Zhuang Liu, Hanzi Mao, Chao-Yuan Wu, Christoph Feichtenhofer, Trevor Darrell, Saining Xie]
year: 2022
venue: "Proceedings of the IEEE/CVF Conference on Computer Vision and Pattern Recognition (CVPR) 2022"
arxiv: "2201.03545"
doi: 10.1109/CVPR52688.2022.01167
summary: "Modernizes a ResNet toward the design of the vision transformer and arrives at ConvNeXt, pure convolutional networks that compete favorably with Swin on ImageNet classification and are on-par or better on COCO detection."
review: draft
---

## What it shows

- A standard ResNet, trained with the recipe of the vision transformers — 300 epochs, [[AdamW]], Mixup, Cutmix, RandAugment, Random Erasing, stochastic depth and label smoothing — rises from 76.1% to 78.8% top-1 on ImageNet-1K without any change of architecture (Section 2.1).
- A roadmap of design changes, each taken from the Swin transformer, turns the ResNet into a pure ConvNet that the paper dubs ConvNeXt: a patchify stem of 4×4 stride-4 convolution (Section 2.2), depthwise convolution with expanded width in the ResNeXt manner (Section 2.3), an inverted bottleneck block of expansion ratio 4 (Section 2.4), a 7×7 depthwise kernel moved to the start of the block (Section 2.5), one [[GELU]] activation per block (Section 2.6), one [[Layer normalization (definition)|layer normalization]] in place of batch normalization per residual block (Section 2.6), and separate 2×2 stride-2 downsampling layers between stages with normalization wherever the spatial resolution changes (Section 2.6).
- The variants differ only in the number of channels, written `C` by the paper, and the number of blocks per stage, written `B`: ConvNeXt-T channels (96, 192, 384, 768) and blocks (3, 3, 9, 3); ConvNeXt-S (96, 192, 384, 768) and (3, 3, 27, 3); ConvNeXt-B (128, 256, 512, 1024) and (3, 3, 27, 3); ConvNeXt-L (192, 384, 768, 1536) and (3, 3, 27, 3); ConvNeXt-XL (256, 512, 1024, 2048) and (3, 3, 27, 3) (Section 3).
- ConvNeXt-L, trained on ImageNet-1K for 300 epochs at 224², reaches 84.3% top-1 with 198M parameters and 34.4G FLOPs, and at 384² reaches 85.5% (Table 1, Section 3.2); pre-trained on ImageNet-22K and fine-tuned on ImageNet-1K it reaches 86.6% at 224² and 87.5% at 384², above Swin-L at 86.3% and 87.3% (Table 1).
- The training recipe (Appendix A.1, Table 5): [[AdamW]] with base learning rate 4e-3, momentum parameters 0.9 and 0.999, weight decay 0.05, batch size 4096, cosine decay after a 20-epoch (ImageNet-1K) or 5-epoch (ImageNet-22K) linear warmup, truncated-normal initialization with standard deviation 0.2, layer scale of initial value 1e-6, stochastic depth of 0.5 for ConvNeXt-L, and exponential moving average with rate 0.9999 for the ImageNet-1K runs; fine-tuning on ImageNet-1K uses learning rate 5e-5, weight decay 1e-8, batch size 512, 30 epochs, cosine decay and no warmup (Appendix A.2, Table 6).
- ConvNeXt backbones achieve on-par or better performance than Swin transformer backbones across model complexities on COCO object detection with Mask R-CNN and Cascade Mask R-CNN, and are significantly better in many cases when scaled up to ConvNeXt-B/L/XL pre-trained on ImageNet-22K (e.g. +1.0 AP) (Section 4, Table 3); on ADE20K semantic segmentation with UperNet the ConvNeXt models achieve competitive performance across model capacities (Section 4, Table 4).
- The isotropic ConvNeXt variants, with the block design and no downsampling, perform on par with ViT and MAE models of similar size on ImageNet-1K (Section 3.3, Table 2).

## Limits

- The paper is an empirical study: no theorem is stated, and every claim is a measurement on the models it trains, at the sizes, resolutions and data sets it lists. The paper states that "Each reported accuracy on the ResNet-50 regime is an average obtained from training with three different random seeds" (Section 2.1), the only statement of its kind it makes; it reports one accuracy per model for the ConvNeXt variants of Table 1 and states no number of runs behind them. The comparison with other models is at the FLOPs, throughput and memory of that paper's measurements.
- The design choices are adaptations: the paper says that all of them "are adapted from vision Transformers" and "are not novel even in the ConvNet literature — they have all been researched separately, but not collectively, over the last decade" (Section 2, closing remarks); the contribution is their combination and the scale at which it is tested.
- The training settings are tuned per variant only in stochastic depth; the paper notes that a more optimal design than its stage compute ratio "is likely to exist" (Section 2.2), and the isotropic variants need a longer warmup and no layer scale for S and B (Appendix A.1).
- The models are trained and evaluated on image classification, detection and segmentation; nothing is said about other modalities, and the fine-tuning at 384² needs a larger crop ratio than at 224² (Appendix A.2).