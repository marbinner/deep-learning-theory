---
type: paper
title: "What Affects Learned Equivariance in Deep Image Recognition Models?"
authors: ["Robert-Jan Bruintjes", "Tomasz Motyka", "Jan van Gemert"]
year: 2023
venue: "CVPR Workshop L3D-IVU, 2023"
arxiv: "2304.02628"
summary: "Measures the translation and rotation equivariance learned in the intermediate features of image classifiers, and finds that data augmentation, smaller capacity and convolutions increase it while a rotation-invariant task does not."
review: draft
---

## What it shows

- Section 3: a measure of learned equivariance. The invariance of one feature `c` of a layer under a transformation `g` is the similarity between the feature map of the transformed input and that of the original one, and the equivariance of the feature is the maximum of that similarity over all features of the layer, equation (7); the similarity is the Pearson correlation, which does not track the magnitude of the activations the way cosine similarity does (Section 3.3, Figure 2). Averaging over the features of a layer gives the layer's invariance or equivariance; invariance is the special case of equivariance, and the two are referred to together as learned equivariance.
- Section 4.2: on six ImageNet-trained models (EfficientNet-B6, EfficientNet-B7, ResNeXT-101, Inception-V3, the Vision Transformer and MLP-Mixer), the Spearman rank correlation between learned translation equivariance in the Early and Middle parts and validation accuracy is positive, and almost perfect in the Final part; for rotation the correlation before global average pooling is small. The source notes that six models are too few to conclude much.
- Sections 4.4 and 4.5: on CIFAR-10 with a ResNet-44, random crops and RandAugment raise the learned translation equivariance of the Middle, Late and Final parts while horizontal flips and CutMix do not; on WideResNet-40 models whose number of channels is scaled by a factor in the set {1, 2, 4, 8}, the wider the model the lower the translation equivariance it learns, although the final invariance is the same.
- Section 4.6: the four CNNs show more translation and rotation equivariance than the two transformer variants in their Early and Middle parts; high equivariance in the intermediate parts does not imply high equivariance in the Final part.
- Section 4.3: training a 7-layer CNN on MNIST6 made rotation-invariant (MNIST6-Rot-Inv) or rotation-equivariant (MNIST6-Rot-Eq) does not significantly increase the learned rotation equivariance of the intermediate features over training on untransformed MNIST6; the equivariance decreases with depth up to global average pooling, and is much larger than the invariance in the Early and Middle parts.

## Limits

- The measure applies to affine transformations of a discrete grid only: the transformation must map the discrete domain to itself, so rotations other than multiples of 90 degrees and non-integer scalings are out of reach (the paper's own Limitations paragraph).
- The ImageNet correlation rests on six pre-trained checkpoints; the source says so itself.
- The measurements of Sections 4.3–4.6 are on CIFAR-10 and MNIST variants at small scale; the source does not test whether what increases learned equivariance also increases accuracy at that scale.
- The augmentation experiment compares augmentation policies by the equivariance they induce, not by the accuracy they buy; the source does not measure accuracy under each augmentation.