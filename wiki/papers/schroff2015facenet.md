---
type: paper
title: "FaceNet: A Unified Embedding for Face Recognition and Clustering"
authors: [Florian Schroff, Dmitry Kalenichenko, James Philbin]
year: 2015
venue: "2015 IEEE Conference on Computer Vision and Pattern Recognition (CVPR), pp. 815-823"
arxiv: "1503.03832"
doi: 10.1109/CVPR.2015.7298682
summary: Introduces FaceNet, a deep convolutional network trained with a triplet loss to map face images to a 128-dimensional Euclidean embedding in which squared distance measures identity, and reports 99.63% accuracy on LFW.
review: draft
---

## What it shows

- Learns the embedding directly with a triplet loss (Section 3.1, Equation 3), rather than taking an intermediate bottleneck layer of a classifier trained on known identities (Section 1).
- Defines the loss on triplets of an anchor, a positive of the same identity and a negative of another identity: the squared distance from the anchor to the positive plus a margin must be smaller than the squared distance from the anchor to the negative, and the loss sums the positive part of the violation over the triplets (Section 3.1).
- Selects triplets online within mini-batches of around 1,800 exemplars, with about 40 faces per identity, and uses semi-hard negatives, which are further from the anchor than the positive but inside the margin (Section 3.2); the margin is set to 0.2 (Section 3.3).
- Trains two families of convolutional networks: a Zeiler&Fergus style network with $1{\times}1$ convolutions of 22 layers, 140 million parameters and 1.6 billion FLOPS per image, and Inception style networks from 4.3 million to 26 million parameters, with the main model NN2 at 7.5 million (Section 3.3).
- Uses between 100 and 200 million face thumbnails of about 8 million identities for training (Section 5).
- Reports 99.63% accuracy on Labeled Faces in the Wild with an extra face alignment step, 98.87% with a fixed center crop, and 95.12% on the YouTube Faces database (Sections 5.6 and 5.7).
- Reports that a 128-dimensional embedding can be quantized to 128 bytes without loss of accuracy, and that embeddings of 64 to 512 dimensions differ statistically insignificantly on the hold-out set (Section 5.4, Table 5).

## Limits

- The paper states no theorem. The comparison with pair-based losses is not run: it says that it did not directly compare the losses, and gives the reason it believes the triplet loss to be more suitable for face verification (Section 3).
- The 99.63% figure on LFW uses a proprietary face detector run on the provided thumbnails, and the threshold is selected on nine of the ten splits (Section 5.6).
- All measurements are on face verification, recognition and clustering with convolutional networks; the paper does not test the loss on another task.
