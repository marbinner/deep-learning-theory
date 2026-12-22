---
type: paper
title: "End-to-end Learning of a Convolutional Neural Network via Deep Tensor Decomposition"
authors: ["Samet Oymak", "Mahdi Soltanolkotabi"]
year: 2018
venue: "arXiv preprint"
arxiv: "1805.06523"
summary: Studies deep convolutional networks with one filter per layer and patches that do not overlap, and shows that a rank-one fit to a tensor built from the data gives all the filters approximately, from about as many samples as weights.
review: draft
---

## What it shows

- Defines the model: a convolutional network of any depth with one filter in each layer, whose stride equals the length of the filter, so that the patches of a layer do not overlap; the inputs are standard Gaussian and the labels are the outputs of such a network with fixed filters (Section 2, Eqs. (2.1) and (2.2)).
- Builds a tensor from the data, the average of the centred label times the input written as an array with one index for each layer, and shows that it concentrates around its mean at a rate set by the total number of filter weights (Section 3 and Theorem 4.2).
- Shows that the mean of this tensor is close to a multiple of the outer product of the filters when the activations are smooth, the filters are spread over their coordinates and the filters are long compared with the square of the depth (Theorem 4.7).
- Combines the two: the unit vectors whose outer product fits the empirical tensor best have a large inner product with the filters of every layer once the number of samples is of the order of the total number of filter weights, up to the signs and the scales of the filters. A part of the error does not fall with the number of samples; it is of the order of the depth over the square root of the length of the shortest filter (Theorem 4.8).

## Limits

- The theorem is about the maximizer of a rank-one tensor fit. The paper says that it believes the usual algorithms find it for this tensor, and leaves that to future work (Section 3, footnote 2).
- The inputs are Gaussian, the labels have no noise, and the learner knows the architecture (Theorem 4.8).
- Training by gradient descent is not analysed; the paper proposes its estimate as a start for local search methods (Section 1).
