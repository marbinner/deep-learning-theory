---
type: paper
title: "From Principal Subspaces to Principal Components with Linear Autoencoders"
authors: ["Elad Plaut"]
year: 2018
venue: "arXiv preprint"
arxiv: "1804.10253"
summary: Notes that a linear autoencoder trained to reconstruct its input spans the principal subspace but does not learn the principal directions, and proposes recovering them by taking the singular vectors of the trained weight matrices.
review: draft
---

> [!notation]
> - $U$ — the source's matrix of left singular vectors in the SVD of the decoder; its first $m$ columns are the recovered loading vectors.
> - $V$ — the source's matrix of right singular vectors in the SVD of the decoder.

## What it shows

- Background, citing Bourlard & Kamp (1988) and Baldi & Hornik (1989): a linear autoencoder with a squared-error cost trains weights that span the principal subspace, the span of the first loading vectors, but the weights are not the loading vectors themselves (Section I, Section II-G).
- At a critical point of the reconstruction loss, the encoder is the left Moore–Penrose pseudoinverse of the decoder, so the problem reduces to one matrix and the product is the orthogonal projection onto the decoder's column space (Section II-G, reporting Baldi & Hornik 1989).
- Bourlard & Kamp (1988) and Baldi & Hornik (1989) show that the decoder is a minimizer of the unconstrained problem if and only if its column space is spanned by the first $m$ loading vectors, so the trained weights give the principal subspace but only up to an unknown orthogonal transformation: the bottleneck coordinates are correlated, not sorted by variance, and the solutions for different bottleneck sizes are not nested (Section II-G, reporting [1] and [2]).
- The proposal, stated as a hypothesis: the first $m$ loading vectors of the data are the first $m$ left singular vectors of the decoder that minimizes the reconstruction loss. The paper notes that an earlier version of this work attempted to prove this statement, but was found to be erroneous (Section III). The conclusion the paper draws from the hypothesis is that a linear autoencoder can be used not only to project data onto the principal subspace but to perform principal component analysis, by applying an SVD to the weight matrix of one of the two layers (Section V); the paper gives no proof.
- Experiments on MNIST (784 to 16) and CUB-200-2011 (196,608 to 36), trained with Adam and weight decay: the recovered vectors match the loading vectors computed by SVD of the centered data up to sign (MNIST), and the covariance in the transformed coordinates is approximately diagonal with descending diagonal for both data sets (Section IV, Figures 2, 3, 5, 6). On CUB-200-2011 the data did not fit in memory, so no comparison with SVD of the whole data set was made (Section IV-B).

## Limits

The paper states its recovery claim as a hypothesis and reports that an earlier attempt to prove it was erroneous; it gives no theorem. The experiments are trained with Adam and weight decay, which the source notes "was also found to be beneficial" without giving its value (Section IV). Kunin et al. [[kunin2019landscapes]] attribute the recovery to the $L_2$ regularization used in training, and prove it for the regularized model.