---
type: result
summary: Standard convolutional networks and multilayer perceptrons fit randomly labelled image data, reaching zero training error on CIFAR-10 and near-perfect accuracy on ImageNet, with test error at the chance level.
rigor: empirical
provenance: published
source: "[[zhang2017understanding]]"
locator: "Section 2.1, Tables 1 and 2"
about: ["[[Memorization of random labels]]", "[[Generalization puzzle]]"]
architectures: ["[[Convolutional networks]]", "[[Multilayer perceptron]]"]
review: draft
---

For Inception, AlexNet and multilayer perceptrons on CIFAR-10, and Inception V3 on ImageNet, trained with the architecture, optimizer and hyperparameters used for the true labels, replacing every label by one drawn independently of its input leaves stochastic gradient descent able to fit the training set: nearly perfectly on CIFAR-10 and to 95.20% top-1 on ImageNet.

- On CIFAR-10, Inception, AlexNet, a three-layer multilayer perceptron with 512 hidden units per layer and a one-hidden-layer one with 512 hidden units reach 100.0%, 99.82%, 100.0% and 99.34% training accuracy respectively. The paper writes that the same runs on ImageNet with all explicit regularizers off reach 95.20% top-1 training accuracy.
- On ImageNet, Inception V3 reaches 95.20% top-1 and 99.14% top-5 training accuracy. The paper writes that 95.20% is "still very surprising" for a million random labels from 1000 categories.
- Test accuracy is at the chance level: 9.78% and 10.12% for Inception with and without batch normalization, 9.86% for AlexNet, 10.48% and 10.61% for the two multilayer perceptrons on CIFAR-10, whose chance level is 10%, and 0.11% top-1 on ImageNet, whose chance level is 0.1%.

The same fits occur when the inputs, rather than the labels, are randomized: with one pixel permutation shared by all images, with a different random pixel permutation for each image, and with independent Gaussian pixels whose mean and variance match the dataset.

## Method

The experiments use CIFAR-10, with 50,000 training and 10,000 validation images of size $32 \times 32$ and 10 classes, and ImageNet ILSVRC 2012, with 1,281,167 training and 50,000 validation images and 1,000 classes. On CIFAR-10 the architectures are a small Inception adapted to $28 \times 28$ inputs, a small AlexNet with two convolutional and two fully connected layers, and multilayer perceptrons with one or three hidden layers of 512 units. On ImageNet the architecture is Inception V3.

Training on CIFAR-10 uses stochastic gradient descent with momentum $0.9$, an initial learning rate of $0.1$ for Inception and $0.01$ for AlexNet and the multilayer perceptrons, and a decay factor of $0.95$ per epoch. ImageNet uses distributed asynchronous stochastic gradient descent with 50 workers in the TensorFlow setup of the paper. The random-label runs use the hyperparameters of the true-label runs, with weight decay, dropout and other explicit regularizers turned off unless the text says otherwise.

Random labels are drawn uniformly from the classes, independently of the inputs, and are kept fixed across epochs. For partially corrupted labels, each label is replaced independently with probability $\rho$ by a uniformly random class. For shuffled pixels, one random permutation of the pixels is chosen and applied to every image in the training and test sets. For random pixels, a different random permutation is applied to each image. For Gaussian pixels, each image is drawn from a Gaussian distribution with the mean and variance of the dataset.

> [!notation]
> - $\rho$ — the probability that a training label is replaced by a uniformly random class.

## Remarks

- The ImageNet run is not the only one below 100%: on CIFAR-10, AlexNet reaches 99.82% and the one-hidden-layer MLP 99.34% training accuracy. The authors write that hyperparameter tuning could probably make the ImageNet run reach 100%.
- The theoretical part of the paper concerns representation, not the optimization path; [[Two-layer ReLU networks can represent any labelling of a finite sample]] states it.