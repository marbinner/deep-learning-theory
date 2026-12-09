---
type: paper
title: "Empirical Analysis of the Hessian of Over-Parametrized Neural Networks"
authors: [Levent Sagun, Utku Evci, V. Ugur Guney, Yann Dauphin, Leon Bottou]
year: 2017
venue: "arXiv preprint; ICLR 2018 Workshop track"
arxiv: "1706.04454"
doi: 10.48550/arXiv.1706.04454
summary: Measures the exact Hessian of small trained networks and finds a dense bulk near zero with a handful of outliers whose number matches the number of classes, while widening the network only scales the bulk.
review: draft
---

## What it shows

- At a random initialization and at the end of full-batch gradient descent training, the exact spectrum of the Hessian of a small fully connected network has two parts: a bulk centred near zero, mostly flat directions, and a small number of outliers far from it ([[Hessian spectrum]]).
- On a synthetic data set of $k$ Gaussian clusters with a fully connected network, the number of large eigenvalues above a visible gap matches the number of classes $k$ exactly in the experiment of its Figure 2, over the values 2, 5, 10, 20 and 50; in the nineteen rows of its Table 1 the count equals $k$ under some of its three cutoff rules and not under others.
- With the data, the architecture and the algorithm fixed and the number of hidden units raised from 10 to 70 on MNIST, the right edge of the spectrum keeps its shape: growing the network scales the bulk and leaves the outliers alone.
- With a mini-batch of 10 and one of 512 at the same learning rate, the large-batch run ends at a point with larger positive eigenvalues.
- Negative eigenvalues remain at the end of training, orders of magnitude smaller than the positive outliers; the paper reads them as coming only from the second term of the generalized Gauss-Newton decomposition.
- Through the generalized Gauss-Newton decomposition, the paper argues that the second term can be dropped near a minimum, which leaves a matrix of rank at most the number of samples and so at least as many trivial eigenvalues as the network has parameters in excess of the number of samples.

> [!notation]
> - $M$ — in the paper's notation, the number of parameters of the network.
> - $N$ — in the paper's notation, the number of training examples.

## Limits

- The exact Hessian is computed for fully connected networks of a few thousand parameters and for one convnet on a subsample of MNIST; the paper does not reach the scale of the architectures that [[papyan2018full]] and [[ghorbani2019investigation]] later measure.
- The claim that the second term of the decomposition can be ignored is an argument, not a theorem: it needs the per-example loss derivative and the per-example Hessian of the model output to be uncorrelated.
- The paper itself calls its notions of data complexity and over-parameterization vague, and its remarks say that its measured quantities are relative, not absolute.
- The identifier resolves to the arXiv preprint; its last version carries the comment "Minor update for ICLR 2018 Workshop Track presentation". The record found for it names that workshop, not the main conference.