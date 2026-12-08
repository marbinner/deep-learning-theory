---
type: result
summary: In the experiments of Lee and coauthors, the test accuracy of the best trained fully connected network approaches that of the neural network Gaussian process as the width grows, and the Gaussian process often has the higher accuracy.
rigor: empirical
provenance: published
source: "[[lee2018deep]]"
locator: "Section 3.1, Table 1 and Figure 1"
uses: ["[[Neural network Gaussian process (definition)]]"]
review: draft
---

In the experiments of [[lee2018deep]] on MNIST and CIFAR-10, the test accuracy of the best fully connected network trained by gradient descent approaches the test accuracy of the corresponding [[Neural network Gaussian process (definition)|neural network Gaussian process]] as the width of the hidden layers grows. The Gaussian process often has the higher test accuracy of the two.

## Method

The comparison networks are fully connected, with the same width at every hidden layer, and are trained on the mean squared error with Adam; the learning rate and the initial weight and bias variances are chosen on a validation set. The activation is ReLU or tanh, dropout is not used, and the class labels are encoded as a one-hot vector with entries $-0.1$ and $0.9$. The training sets have between 100 and 50 thousand examples; MNIST is split into 50 thousand training, 10 thousand validation and 10 thousand test examples, and CIFAR-10 into 45 thousand, 5 thousand and 10 thousand. The Gaussian process uses the covariance of the corresponding infinite-width prior, with the depth and the two variances chosen on the validation set. Test accuracy is reported on the test split.

## Remarks

The finding is an observation from these experiments, not a theorem. The paper says that whether gradient descent approximates Bayesian inference is an open question (Section 4).