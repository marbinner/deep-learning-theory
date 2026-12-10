---
type: paper
title: "Convolutional Rectifier Networks as Generalized Tensor Decompositions"
authors: [Nadav Cohen, Amnon Shashua]
year: 2016
venue: "International Conference on Machine Learning (ICML) 2016, PMLR 48:955-963"
arxiv: "1603.00162"
summary: Proves that convolutional rectifier networks are universal with max pooling but not with average pooling, and that depth efficiency is weaker in them than in convolutional arithmetic circuits.
review: draft
---

## What it shows

- A construction that turns a convolutional arithmetic circuit — a network with linear activation and product pooling — into a convolutional rectifier network, by reading the score function of the former as the grid tensor of the latter under a generalized tensor decomposition (Section 4). The grid tensor of a shallow network is a generalized CP decomposition and that of a deep one with pooling windows of size two a generalized hierarchical Tucker decomposition (equations 6 and 7).
> [!notation]
> - $M$ — the number of templates of the input patches, which is also the number of channels of the first, representation, layer.
> - $N$ — the number of input patches, and so the order of the grid tensor of a score function.
> - $Z$ — the number of hidden channels of the shallow network, the network with global pooling in its single hidden layer.
> - $r_0$ — the number of channels of the first hidden layer of the deep network.

- The shallow and deep networks of its architecture, with rectified linear activation and max pooling, are universal under covering templates, where $Z \ge 2 M^N$ hidden channels of the shallow network suffice to realize any grid tensor (Claim 4); with linear activation and product pooling the same holds (Claim 3).
- With rectified linear activation and average pooling, neither the shallow nor the deep network is universal: the matricized grid tensor has rank at most $2$ for the shallow network and at most $2 M^{N/4}$ for the deep one (Claim 5), and this stays true when the receptive field of the shallow network is expanded to `w × h` with `w·h < N/2 + 1 − log_M N` (Claim 6).
- Depth efficiency holds for the rectified linear unit with max pooling but not completely: there are weight settings of the deep network whose score function a shallow network with fewer than $\min\{r_0, M\}^{N/2} \cdot 2/(MN)$ hidden channels cannot realize (Claim 9), while with positive probability a random weight setting gives a score function that a shallow network with a single hidden channel does realize (Claim 10). With linear activation and product pooling, depth efficiency is complete (Claim 8, an adaptation of theorem 1 of the paper's earlier work).
- The same holds with weight sharing, which is what makes the convolutions standard rather than locally connected: a shallow network with shared weights produces only symmetric grid tensors and a deep one only tensors invariant under swapping the two halves of their modes, so neither is universal (Section 5.6.1), while depth efficiency is untouched (Claims 14 to 16).
- A simulation, at three hidden layers, three templates and eight input patches, with weights drawn uniformly from the interval $[-1, 1]$, in which the rank of the matricized grid tensor tends to its maximum as the number of hidden channels per layer takes the values two, four and eight (Figure 5); the paper calls the analysis of this phenomenon future work.

## Limits

- The results are about expressiveness: they say which functions a network of a given architecture can realize, not which it learns, and the paper says so itself where it compares itself with convolutional arithmetic circuits.
- The analysis is stated for the two extremes of the architecture, a shallow network with one hidden layer and global pooling and a deep one with pooling windows of size two; the paper says the analysis carries over to intermediate depths with other pooling windows (Section 4).
- Universality is proved for functions of the grid on a finite set of templates, and "covering templates" — templates whose grid fixes the score function everywhere — are assumed, with their existence argued for natural images from the statistics of image patches rather than proved (Appendix A).
- The rank bounds are for exact realization; the paper argues that they extend to approximation through the singular values left out (Section 5.5.1), and this argument is not a theorem with a stated constant.
- The claim that depth efficiency is more frequent with more channels is a simulation and a sketch, not a proof: the paper says it leaves a complete formal analysis to future work (Section 5.5.2).