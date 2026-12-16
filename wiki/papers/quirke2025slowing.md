---
type: paper
title: "Slowing Learning by Erasing Simple Features"
authors: [Lucia Quirke, Nora Belrose]
year: 2025
venue: "arXiv preprint"
arxiv: "2502.02820"
summary: "Extends moment erasure to polynomial predictors, introduces the quadratic erasure method QLEACE, and reports that quadratic erasure can inject higher-order information that networks exploit."
review: draft
---

## What it shows

- Extends the equivalence between equal class-conditional moments and the optimality of the trivial predictor from linear predictors to polynomial predictors of any degree: for losses convex in the predictor in the sufficiency direction (Theorem 2.2), and for losses with bounded partial derivatives that never vanish off-category and do not depend on the category in the converse (Theorem 2.3), and derives QLEACE, the optimal transport map that matches all class-conditional means and covariances to a common Gaussian Wasserstein barycenter while minimizing expected squared edit (Lemma 2.4, Lemma 2.5 and Theorem 2.6).
- Reports that applying LEACE to CIFAR-10, CIFARNet and SVHN consistently increases the prequential MDL and final loss across the feedforward, convolutional and transformer architectures tested (Section 4 and Figures 4, 6 and 8).
- Reports that QLEACE can inject higher-order Shannon information about class labels, causing a backfiring effect in which Swin V2 and ConvNeXt V2 models on CIFAR-10 and some multilayer perceptrons on CIFARNet first learn slowly and later reach lower loss than on unedited data (Abstract, Section 4 and Figures 3, 7, 8).
- Finds that approximate label-free quadratic erasure avoids injecting label information but leaves part of the quadratic information intact, and that on some datasets it speeds learning compared with LEACE (Sections 2.3 and 4).

## Limits

The experiments are on image classification datasets and the architectures named in the paper. The authors state in the Introduction that known quadratic concept erasure methods are unreliable and should be used with caution, and in Section 5 urge practitioners to exercise caution when applying them.
