---
type: paper
title: "Testing predictions of representation cost theory with CNNs"
authors: [Charles Godfrey, Elise Bishoff, Myles Mckay, Davis Brown, Grayson Jorgenson, Henry Kvinge, Eleanor Byler]
year: 2022
venue: arXiv preprint
arxiv: "2210.01257"
summary: Turns squared-weight regularization of a linear CNN of depth L into a Schatten-p penalty on its frequency blocks, and tests in nonlinear CNNs that frequency sensitivity follows the training images.
review: draft
---

## What it shows

- A linear CNN, written in the discrete Fourier basis, is a feedforward network with block-diagonal weight matrices, one block for each frequency index (Section 3, Lemma 3.12).
- For such a network of depth $L$ trained with a squared penalty on all weights, the problem is equivalent to a problem in the realized linear map, with a Schatten norm of exponent two over the depth on the block of each frequency index (Theorem 4.10). For depth one this is ridge regression and for depth two a LASSO problem (Section 4, Eq. (4.14)).
- Experiments on CIFAR-10 and ImageNette with nonlinear CNNs of several architectures: as the weight-decay coefficient rises, the radial frequency sensitivity of a trained network more closely matches the frequency statistics of the training images (Section 5.2, Figures 1b and 5).

## Limits

The equivalence theorem is for a linear CNN without biases, while the experiments are on nonlinear CNNs with pooling; the paper lists this gap and the unmodelled dynamics of stochastic gradient descent among the reasons that its qualitative predictions are not exact (Section 5.3). The experimental finding is reported in figures, not as a numerical table. The paper is an arXiv preprint; the note gives the year of the first version, 2022, and the text read is the third version, from 2023.