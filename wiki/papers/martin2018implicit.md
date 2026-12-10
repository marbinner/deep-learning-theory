---
type: paper
title: "Implicit Self-Regularization in Deep Neural Networks: Evidence from Random Matrix Theory and Implications for Learning"
authors: [Charles H. Martin, Michael W. Mahoney]
year: 2018
venue: "arXiv preprint, arXiv:1810.01075"
arxiv: "1810.01075"
doi: 10.48550/arXiv.1810.01075
summary: Finds the empirical spectral densities of trained networks' weight matrices heavy-tailed, with power-law tails, and develops a 5+1-phase theory of training ordered by increasing implicit self-regularization.
review: draft
---

## What it shows

- The empirical spectral densities of the correlation matrices of most weight matrices of production-quality trained networks — of twenty-four ImageNet layers from pre-trained models distributed with PyTorch and eighty-two fully connected layers of AllenNLP models on five NLP tasks — are fit by power laws or truncated power laws, and more than $80\%$ of all the layers have fitted exponents in the range $[2, 4]$ (Section 4.4).
- The three heavy-tailed universality classes of random-matrix theory for Pareto-distributed matrix elements — weakly, moderately and very heavy-tailed, set by the tail exponent of the elements — each predict a power-law tail of the empirical spectral density, and the fitted exponents of the trained models place nearly all of them in the moderately heavy-tailed class (Section 4.4).
- The paper orders the six phases of the empirical spectral density — Random-like, Bleeding-out, Bulk+Spikes, Bulk-decay, Heavy-Tailed and Rank-collapse — by increasing amounts of implicit self-regularization, and exhibits them by changing the batch size of one small model (Section 5, Section 7).
- On a small convolutional network (MiniAlexNet) trained on CIFAR-10, reducing the batch size from 500 to 2 moves the empirical spectral densities continuously through the phases, from Random-like through Bulk+Spikes to Heavy-Tailed, while the test error decreases; the paper reads this as the generalization gap showing itself in the spectrum (Sections 6 and 7).

## Limits

- Everything reported is empirical: the paper states no theorem, and its interpretation — that a heavy-tailed spectrum means the network is implicitly self-regularizing and that a smaller power-law exponent means better generalization — is supported by correlations across models, not by a mechanism. Whether the RMT picture extends to overtrained networks is left "for future work" (Section 8.2).
- The power-law fits rely on the Clauset–Shalizi–Newman machinery, whose accuracy the paper bounds to roughly the exponent range 1.5 to 3.5; some of the largest models, InceptionV3 among them, sit at or beyond that range, with anomalously large fitted exponents.
