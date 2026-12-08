---
type: paper
title: "Bayesian deep convolutional networks with many channels are Gaussian processes"
authors: [Roman Novak, Lechao Xiao, Jaehoon Lee, Yasaman Bahri, Greg Yang, Jiri Hron, Daniel A. Abolafia, Jeffrey Pennington, Jascha Sohl-Dickstein]
year: 2019
venue: International Conference on Learning Representations (ICLR) 2019
arxiv: "1810.05148"
summary: Extends the correspondence between wide Bayesian networks and Gaussian processes to convolutional networks, and compares the resulting Gaussian processes with trained convolutional networks.
review: draft
---

## What it shows

- Derives a Gaussian process corresponding to a fully Bayesian convolutional network with many channels, with and without pooling, for strided convolutions and for two settings of padding, in Sections 2 and 3.
- Proves convergence in distribution of the top-layer pre-activations to a Gaussian whose covariance is built layer by layer from the previous covariance, as the number of channels in every hidden layer grows together, under the condition that the nonlinearity is absolutely continuous with an exponentially bounded derivative, in Theorem F.6 and the theorems before it.
- Shows that, without pooling, the Gaussian process of a convolutional network and that of a locally connected network with the same topology are identical, so translation equivariance plays no role in the infinite-channel prior, in Section 5.1.
- Introduces a Monte Carlo estimate of the Gaussian process kernel for architectures whose kernel is too large to compute exactly, in Section 4.
- Reports that trained finite convolutional networks often approach their Gaussian process limit as the number of channels grows, but that with careful tuning trained convolutional networks can outperform it by a significant margin, in Section 5.3 and Figure 6.
- Reports state of the art results for Gaussian processes without trainable kernels on CIFAR-10, in the abstract, Section 6 and the caption of Table 1.

## Limits

- The paper studies the prior at initialization and does not compare finite Bayesian networks with the infinite-channel Gaussian process, as it says in Section 1.
- Max pooling is treated only in a remark, Remark F.1, where its covariance is not computed in closed form.
- The statement that equivariance provides no benefit applies to the Bayesian infinite-channel limit without pooling; the paper says that its experiments suggest, but do not establish, that equivariance helps finite trained convolutional networks.