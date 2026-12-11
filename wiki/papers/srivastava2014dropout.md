---
type: paper
title: "Dropout: A Simple Way to Prevent Neural Networks from Overfitting"
authors: [Nitish Srivastava, Geoffrey Hinton, Alex Krizhevsky, Ilya Sutskever, Ruslan Salakhutdinov]
year: 2014
venue: "Journal of Machine Learning Research 15(56):1929-1958"
url: https://jmlr.org/papers/v15/srivastava14a.html
summary: Presents dropout, which removes each unit of a network at random during training and scales the weights at test time, and reports that it lowers generalization error across several domains.
review: draft
---

## What it shows

- Dropout removes each unit of a network, with its incoming and outgoing connections, independently at random during training, keeping each unit with a fixed probability `p`; at test time no unit is removed and the outgoing weights are multiplied by `p` (Section 1 and Section 4, Figure 2).
- Each training case samples its own thinned network, and forward and backward propagation are done on that sub-network, so training is stochastic gradient descent on the sampled sub-networks that share weights (Section 4 and Section 5.1).
- On MNIST, SVHN, CIFAR-10, CIFAR-100, TIMIT and Reuters-RCV1, adding dropout to a network lowers its test error. Figure 4 compares six MNIST architectures with and without dropout (Appendix B.1), Table 3 adds dropout to a convolutional net on SVHN, Table 4 does the same on CIFAR-10 and CIFAR-100, Table 7 pairs networks with and without dropout on TIMIT, and on Reuters the error falls from 31.05% to 29.62% (Section 6.3). Table 2 compares the MNIST dropout nets with other published methods, as Tables 5 and 6 do on ImageNet; on the alternative-splicing set the paper reports code quality, 567 bits against 440 for a neural net with early stopping (Table 8). The paper says methods that use dropout achieve state-of-the-art results on SVHN, ImageNet, CIFAR-100 and MNIST (Section 11).
- Dropout breaks up co-adaptations: on MNIST autoencoders the hidden units of a dropout net detect edges, strokes and spots where those of a standard net do not, and dropout makes the activations sparser (Sections 7.1 and 7.2, Figures 7 and 8).
- The retention probability is a tunable hyperparameter; with the number of hidden units held fixed, the test error is flat for `p` between 0.4 and 0.8 and rises as `p` approaches one (Section 7.3, Figure 9).
- The test-time weight scaling is a good approximation to averaging the predictions of many sampled thinned networks: the Monte-Carlo average is as good as the scaling at about 50 samples (Section 7.5, Figure 11).
- For linear regression, dropout on the inputs is equivalent in expectation to ridge regression with the penalty scaled by the standard deviation of each input coordinate (Section 9.1).
- Multiplicative Gaussian noise with mean one and variance `(1-p)/p` works as well as or slightly better than Bernoulli dropout (Section 10, Table 10).

## Limits

The paper is empirical: it reports test errors on the data sets it tries, and its account of why dropout helps is a hypothesis that it tests by looking at the features learned (Section 7.1). The equivalence to a penalty is derived only for linear regression (Section 9.1); for logistic regression and deep networks the paper says that a closed-form marginalized model is hard to obtain (Section 9.2). The retention probabilities and the other hyperparameters are those tuned on a validation set for each data set (Appendix A).
