---
type: result
summary: In the experiments of Lee and coauthors, the test accuracy of the best trained fully connected network approaches that of the neural network Gaussian process as the width grows, and the Gaussian process often has the higher accuracy.
rigor: empirical
provenance: published
source: "[[lee2018deep]]"
locator: "Section 3.1, Table 1 and Figure 1"
assumes: ["[[MNIST]]", "[[CIFAR-10]]", "[[Gaussian initialization of a fully connected network]]", "[[Squared loss]]", "[[Adam]]"]
uses: ["[[Neural network Gaussian process (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

In the experiments of [[lee2018deep]] on MNIST and CIFAR-10, the test accuracy of the best fully connected network trained by gradient descent approaches the test accuracy of the corresponding [[Neural network Gaussian process (definition)|neural network Gaussian process]] as the width of the hidden layers grows. The Gaussian process often has the higher test accuracy of the two.

```quote
Performance: We find that the NNGP often outperforms trained finite width networks. See Table 1 and Figure 1. [...]

We additionally find the performance of the best finite-width NNs, trained with a variant of SGD, approaches that of the NNGP with increasing layer width. [...]

Figure 1: The NNGP often outperforms finite width networks, and neural network performance more closely resembles NNGP performance with increasing width. Test accuracy and mean squared error on MNIST and CIFAR-10 dataset are shown for the best performing NNGP and best performing SGD trained neural networks for given width.
```

## Method

The comparison networks are fully connected, with the same width at every hidden layer, and are trained on the mean squared error with Adam; the learning rate, the weight decay, the initial weight and bias variances and the mini-batch size are chosen on the validation set by random search. The activation is ReLU or tanh, dropout is not used, and the class labels are encoded as a one-hot vector with entries $-0.1$ and $0.9$. The training sets have between 100 and 50,000 examples; MNIST is split into 50 thousand training, 10 thousand validation and 10 thousand test examples, and CIFAR-10 into 45 thousand, 5 thousand and 10 thousand. The Gaussian process uses the covariance of the corresponding infinite-width prior, with the depth and the two variances chosen on the validation set. Test accuracy is reported on the test split.

## Remarks

The finding is an observation from these experiments, not a theorem. The paper says that whether gradient descent approximates Bayesian inference is an open question (Section 4).