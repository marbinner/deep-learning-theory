---
type: result
summary: In convolutional and recurrent networks, generalization error rises with training time and with the step size, while the parameter distance between two models trained on samples differing in one example grows sub-linearly.
rigor: empirical
provenance: published
source: "[[hardt2016train]]"
locator: "Section 6 and Figures 1 to 9"
assumes: ["[[Stochastic gradient descent (definition)]]", "[[Cross-entropy loss]]", "[[Squared loss]]", "[[MNIST]]", "[[CIFAR-10]]", "[[ImageNet]]", "[[Penn Treebank]]"]
architectures: ["[[Convolutional networks]]", "[[Recurrent networks]]"]
quantity: ["[[Generalization gap (definition)]]"]
about: ["[[Algorithmic stability]]"]
review: draft
---

On CIFAR-10 with a three-layer convolutional network, on MNIST with a two-layer convolutional network, on ImageNet with AlexNet and on the Penn Treebank language-modelling task with a two-layer LSTM, [[hardt2016train]] train with stochastic gradient descent on samples that differ in one example and record two quantities against the number of steps: the Euclidean distance between the parameters of the two models, and the generalization error, the absolute difference between the test error and the training error. The models are trained on the [[Cross-entropy loss|cross-entropy loss]], and the MNIST experiment is repeated with the [[Squared loss|squared loss]]. They report that, typically, halving the step size roughly halves the generalization error, that the parameter distance grows sub-linearly in the number of steps even where their theory gives an exponential bound, that the parameter distance and the generalization error often move in tandem and seem to be closely related, and that artificially placing the corrupted data point at the first step of stochastic gradient descent can make the parameter distance grow significantly faster subsequently.

```quote
Typically, halving the step size roughly halves the generalization error.
This behavior is fairly consistent for both generalization error
defined with respect to classification accuracy and cross entropy (the loss function used
for training).
[...]
We evaluate the Euclidean distance between the parameters of two models trained on two
copies of the data differing in a random substitution. We observe that the parameter distance
grows sub-linearly even in cases where our theory currently uses an exponential bound. This
shows that our bounds are pessimistic.
[...]
There is a close correspondence between the parameter distance and generalization
error.
[...]
Our experiments show that these two quantities
often move in tandem and seem to be closely related.
[...]
When measuring parameter distance it is indeed important that SGM does
not immediately encounter the random substitution, but only after some progress
in training has occurred. If we artificially place the corrupted data
point at the first step of SGM, the parameter distance can grow significantly
faster subsequently. This effect is most pronounced in the ImageNet experiments, as displayed in Figure 7.
```

## Method

The source trains each of the four models twice, on the $n-1$ examples that remain, and on a sample obtained by putting the removed example back in place of a random one, with the same random seed; it measures the Euclidean distance between the parameters layer by layer every $100$ updates and the training and test errors once per epoch. The CIFAR-10 network is a standard three-layer convolutional network without weight decay, dropout or data augmentation, trained with constant step sizes for $20$ and $60$ epochs; the MNIST network is LeNet-like with $20$ and $50$ hidden units in its convolutional layers and a minibatch of $60$, also run with a squared loss in one variant; the ImageNet model is AlexNet with its usual regularization, and one experiment removes data augmentation to exaggerate overfitting; the recurrent model is a two-layer LSTM with $200$ units per layer, minibatch $20$, unrolled for $20$ steps.

## Remarks

- The curves are reported in the figures of Section 6 and not in a table; the four findings are stated in the text of Section 6, and the locator names the section and the figures.
- The step size is the variable that the paper varies for the first finding; the number of epochs is varied for the CIFAR-10 curves.
- The paper says the parameter distance is a stronger notion than stability, so a slow growth of the distance is sufficient for stability but not necessary; it uses the generalization error as the weaker, direct proxy.
- The observation is about models and datasets that the source chooses; it reports the initialization of the LSTM (weights with mean zero and standard deviation $0.1$, hidden states zero) and for the other models only the shared random seed, and it does not claim that the same behaviour holds at other step sizes or for other architectures.