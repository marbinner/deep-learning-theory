---
type: paper
title: "Invariant Scattering Convolution Networks"
authors: ["Joan Bruna", "Stéphane Mallat"]
year: 2013
venue: "IEEE Transactions on Pattern Analysis and Machine Intelligence, 35(8), 1872-1886"
arxiv: "1203.1513"
doi: 10.1109/TPAMI.2012.230
summary: Introduces the wavelet scattering transform, a fixed cascade of wavelet convolutions, moduli and averaging, with its translation invariance, deformation stability and digit and texture classification results.
review: draft
---

## What it shows

- A scattering network computes a translation invariant representation by cascading wavelet transforms, the pointwise modulus and an averaging window (Sections II-B and II-C).
- The scattering transform is nonexpansive, preserves the signal energy for an admissible wavelet, and its energy along paths of a given length decays as the length grows (Section III-A, equations (10) and (11), attributed to the analysis of Mallat's *Group invariant scattering*).
- The windowed scattering transform is Lipschitz continuous to deformations (Section III-A, equation (13), attributed to the same analysis).
- With a Morlet wavelet and at most two layers, a scattering representation followed by a Gaussian-kernel SVM reaches 0.43% test error on MNIST at the full training set, and the affine PCA classifier reaches 0.2% on CUReT (Section IV, Tables IV and IX).

## Limits

The theorems are stated for square-integrable signals with an admissible wavelet filter bank, not for trained networks; the classification experiments are on handwritten digits and textures, at the scales and with the classifiers of the paper. The paper does not prove that a trained convolutional network performs the same computation; it reads the scattering network as a model that explains properties of deep convolutional networks.
