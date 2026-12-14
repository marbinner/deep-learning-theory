---
type: paper
title: "U-Net: Convolutional Networks for Biomedical Image Segmentation"
authors: [Olaf Ronneberger, Philipp Fischer, Thomas Brox]
year: 2015
venue: "Medical Image Computing and Computer-Assisted Intervention – MICCAI 2015, Lecture Notes in Computer Science, Springer, pp. 234-241"
arxiv: "1505.04597"
doi: 10.1007/978-3-319-24574-4_28
summary: Introduces the U-Net, a fully convolutional encoder-decoder for pixel-wise segmentation whose expansive path concatenates cropped contracting-path features, and reports state-of-the-art segmentation on two biomedical benchmarks.
review: draft
---

## What it shows

- Introduces a network with a contracting path and a symmetric expansive path: each step of the expansive path upsamples, halves the channels with a 2x2 convolution, concatenates with the correspondingly cropped feature map of the contracting path, and applies two 3x3 convolutions each followed by a ReLU (Section 2). The network has no fully connected layers and uses only the valid part of each convolution (Section 1).
- Reports that high resolution features of the contracting path are combined with the upsampled output so that the network localizes and uses context at the same time, and that the many feature channels of the upsampling part propagate context information to higher resolution layers (Section 1).
- Reports a warping error of 0.0003529 and a rand error of 0.0382 on the EM segmentation challenge, better than the sliding-window network of Ciresan et al. 2012 (Section 4, Table 1), and an IOU of 92% on PhC-U373 and 77.5% on DIC-HeLa on the ISBI cell tracking challenge 2015, against second-best algorithms of 83% and 46% (Section 4, Table 2).
- Reports that the network trains end-to-end from very few annotated images with elastic-deformation augmentation, and that segmentation of a 512x512 image takes less than a second on a recent GPU (Abstract; Sections 3.1 and 5).

## Limits

The paper reports experiments on two biomedical segmentation tasks and the EM segmentation challenge; it does not measure the effect of the skip connections themselves, which the architecture keeps fixed.
