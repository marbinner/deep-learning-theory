---
type: paper
title: "Deep neural networks as Gaussian processes"
authors: [Jaehoon Lee, Yasaman Bahri, Roman Novak, Samuel S. Schoenholz, Jeffrey Pennington, Jascha Sohl-Dickstein]
year: 2018
venue: International Conference on Learning Representations (ICLR) 2018
arxiv: "1711.00165"
summary: Derives the correspondence between infinitely wide deep fully connected networks and Gaussian processes, computes the kernel efficiently, and compares the resulting Bayesian predictions with trained networks.
review: draft
---

## What it shows

- Derives, by taking the width of each hidden layer to infinity in succession, that the output of a deep fully connected network with an i.i.d. prior over its weights and biases is a Gaussian process, and gives the covariance as the recursion of Section 2.3, Equations (4)–(6).
- Gives an algorithm that computes the covariance matrix numerically by a two-dimensional lookup table in the variance and the correlation, for any well-behaved nonlinearity, in Section 2.5.
- Reproduces the closed form of the recursion for the ReLU nonlinearity, Equation (11) of Appendix B, which the paper attributes to Cho and Saul (2009).
- Performs exact Bayesian regression with the Gaussian process on MNIST and CIFAR-10, treating classification as regression, and reports that the test accuracy of the best trained finite-width network approaches that of the corresponding Gaussian process as the width grows, and that the Gaussian process often outperforms the trained networks, in Section 3.1, Table 1 and Figure 1.
- Reports that the predictive uncertainty of the Gaussian process is strongly correlated with the prediction error of the Gaussian process, in Section 3.1 and Figure 3.
- Connects the performance of the Gaussian process to the phase diagram of signal propagation in random networks, in Section 3.2 and Figure 4.

## Limits

- The derivation takes the widths to infinity one layer after another. [[matthews2018gaussian]] prove convergence when the widths grow together, and say that the argument of this paper depends on the sequential limit.
- The experiments train the comparison networks by stochastic gradient descent; the paper says that it is an open question whether gradient descent approximates Bayesian inference, in Section 4.
- Classification is treated as regression on class labels rather than through a softmax likelihood, as the paper states in Section 1.2.
- The correspondence is a statement about the prior over functions at initialization, not about a trained network.