---
type: paper
title: "Improving neural networks by preventing co-adaptation of feature detectors"
authors: [Geoffrey E. Hinton, Nitish Srivastava, Alex Krizhevsky, Ilya Sutskever, Ruslan R. Salakhutdinov]
year: 2012
venue: "arXiv preprint arXiv:1207.0580"
arxiv: "1207.0580"
summary: "Introduces dropout: each hidden unit is omitted at random with probability 0.5 on every training case, preventing co-adaptations; the test-time mean network approximates the average of exponentially many thinned networks."
review: draft
---

## What it shows

- The dropout procedure: on each presentation of each training case each hidden unit is randomly omitted from the network with a probability of 0.5, so a hidden unit cannot rely on other hidden units being present (introduction).
- The co-adaptation account of why dropout helps: overfitting comes from feature detectors tuned to work well together on the training data; randomly omitting units prevents the complex co-adaptations in which a feature detector is only helpful in the context of several other specific ones, and each neuron learns a feature that is generally helpful across the combinatorially large variety of internal contexts (abstract and introduction).
- The model-averaging reading: dropout is a very efficient way of performing model averaging with neural networks; there is almost certainly a different network for each presentation of each training case but all of them share the same weights for the hidden units that are present (introduction). At test time the mean network contains all the hidden units with their outgoing weights halved, which for a single hidden layer with a softmax output is exactly equivalent to the geometric mean of the probability distributions over labels predicted by all $2^n$ possible networks, $n$ being the number of units, and in practice gives very similar performance to averaging over a large number of dropout networks (introduction).
- Dropout seen as an extreme form of bagging: each model is trained on a single case and each parameter is strongly regularized by sharing it with the corresponding parameter in all the other models; this is a much better regularizer than the standard method of shrinking parameters towards zero (section on related work).
- The MNIST results: without data enhancements, pre-training or weight sharing the best published result for a standard feedforward network is 160 errors on the test set; 50% dropout in all hidden layers with separate L2 constraints on the incoming weights of each hidden unit reduces it to about 130 errors, and dropping a random 20% of the input pixels as well reduces it to about 110 (figure 1); with generative pre-training and dropout fine-tuning, a deep Boltzmann machine reaches a mean of 79 errors, a record for methods that use no prior knowledge or enhanced training sets (appendix A).
- The results on the other benchmarks: TIMIT frame recognition improves from 22.7% without dropout to 19.7% with it, a record for methods that use no information about speaker identity; CIFAR-10 error goes from 16.6% to 15.6% with dropout in the last hidden layer; ImageNet error from 48.6% to a record 42.4% with 50% dropout in the sixth hidden layer; Reuters error from 31.05% to 29.62% with 50% dropout (sections on the benchmarks and appendices C, E).
- The effect on features: the first-layer features a 784-500-500 network learns without pre-training are simpler with dropout and look like strokes, whereas the ones learned by standard backpropagation are difficult to interpret, which the paper reads as dropout forcing the model to learn good features that are less co-adapted (appendix A.3, figure 5).
- The training details that make dropout work: an L2 constraint on the incoming weight vector of each hidden unit instead of an L2 penalty on the whole weight vector, a large decaying learning rate, high momentum, and 50% dropout in all hidden layers, with often better results from retaining more than 50% of the inputs (introduction and appendix A.1).

## Limits

- The paper is a preprint of 2012 with no journal or conference version recorded on its arXiv page; its results are 2012 numbers against the methods each benchmark names.
- The co-adaptation account is an interpretation: the paper supports it with the first-layer features of one discriminative 784-500-500 network on MNIST and with the benchmark improvements, and does not measure co-adaptation directly.
- The exact equivalence of the mean network with the geometric mean of all $2^n$ networks is stated for a single hidden layer with a softmax output; for other architectures the mean network is an approximation that gives very similar performance to averaging over a large number of dropout networks.
- The paper reports no theoretical analysis of dropout: it gives no derivation of a regularizer, for linear regression or otherwise, and its account of why dropout works is the co-adaptation story supported by feature pictures and benchmark results.