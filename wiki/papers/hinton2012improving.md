---
type: paper
title: "Improving neural networks by preventing co-adaptation of feature detectors"
authors: [Geoffrey E. Hinton, Nitish Srivastava, Alex Krizhevsky, Ilya Sutskever, Ruslan R. Salakhutdinov]
year: 2012
venue: "arXiv preprint"
arxiv: "1207.0580"
summary: Introduces dropout, which randomly omits hidden units on each training case to prevent feature detectors from co-adapting, and reports lower test error on MNIST, TIMIT, CIFAR-10, ImageNet and Reuters.
review: draft
---

## What it shows

- Dropout omits each hidden unit from the network independently with probability 0.5 on each presentation of each training case, so that a hidden unit cannot rely on other hidden units being present, and this prevents the complex co-adaptations that fit the training data but not the test data (Abstract and the second paragraph of the main text).
- At test time the network is used without dropout as a "mean network" that contains all the hidden units but halves their outgoing weights, to compensate for the fact that twice as many are active (the paragraph after the one on stochastic gradient descent). For a single hidden layer of `N` units with a softmax output, the mean network is exactly the geometric mean of the distributions predicted by all `2^N` dropout networks (same paragraph).
- On MNIST, 50% dropout of the hidden units with a constraint on the incoming weight norm reduces the 160 test errors of the best standard feedforward network to about 130, and adding 20% dropout of the input pixels reduces them to about 110; dropout fine-tuning of a pre-trained deep belief net and deep Boltzmann machine gives 92 and a mean of 79 errors (the MNIST paragraphs and Appendix A).
- On TIMIT, 50% dropout of the hidden units and 20% of the input units improves the frame recognition rate from 22.7% to 19.7%, a record for methods that use no speaker identity (the TIMIT paragraph and Appendix B).
- On CIFAR-10, dropout in the last hidden layer reduces the error rate from 16.6% to 15.6%, and on ImageNet, 50% dropout in the sixth hidden layer reduces it from 48.6% to 42.4% (the CIFAR-10 and ImageNet paragraphs and Appendices D and E).
- On Reuters, 50% dropout reduces the error rate from 31.05% to 29.62% (the Reuters paragraph and Appendix C).
- The paper reports that it tried various dropout probabilities, that dropout in all hidden layers works better than in one, and that for the inputs it is often better to retain more than 50% (the paragraph after the Reuters results).

## Limits

The evidence is empirical: the paper reports test errors on five tasks and gives no generalization bound or convergence guarantee. The main experiments use a retention probability of 0.5 for hidden units and 0.8 for input units (20% of the input pixels are dropped), chosen as a default, and the paper reports that other probabilities were tried, that more extreme ones tended to be worse, that dropout in all hidden layers works better than in one, that for the inputs it is often better to retain more than 50%, and that the per-unit probabilities can be adapted on a validation set. The paper states the exact equivalence of the mean network and the geometric mean for a single hidden layer with a softmax output; for deeper networks it reports that the mean network gives performance similar to averaging over many dropout networks.

A longer version of this work is [[srivastava2014dropout]], which states dropout for a general retention probability, adds experiments on SVHN and CIFAR-100, and derives the linear-regression penalty.
