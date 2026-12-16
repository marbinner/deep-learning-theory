---
type: result
summary: In small MNIST and CIFAR-10 networks, the Forward-Forward algorithm reaches test error close to backpropagation, though it trains more slowly and is slightly worse on CIFAR-10.
rigor: empirical
provenance: published
source: "[[hinton2022forward]]"
locator: "Sections 3.3-3.4 and Section 4, Table 1"
assumes: ["[[MNIST]]", "[[CIFAR-10]]", "[[Forward-Forward algorithm]]", "[[Fully connected ReLU network with four hidden layers of 2000 units]]", "[[Locally connected CIFAR-10 network with two or three hidden layers of 3072 units]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [initialization, objective, regime]
review: draft
---

For a fully connected network with four hidden layers of $2000$ rectified linear units on MNIST, the [[Forward-Forward algorithm]] reaches $1.36\%$ test error after 60 epochs, while backpropagation reaches similar test performance in about 20 epochs; with jittered training data the same network reaches $0.64\%$ test error after 500 epochs. On CIFAR-10 with locally connected networks of two or three hidden layers of $3072$ rectified linear units, the source reports that Forward-Forward is only slightly worse than backpropagation and that the gap does not increase with more hidden layers, though backpropagation reduces the training error much more quickly.

```quote
A network with 4 hidden layers each containing 2000 ReLUs and full connectivity between layers gets 1.36% test errors on MNIST after 60 epochs. Backpropagation takes about 20 epochs to get similar test performance.
[...]
If we train the same net for 500 epochs with this augmented data, we get 0.64% test error which is similar to a convolutional neural net trained with backpropagation.
[...]
Although the test performance of FF is worse than backpropagation it is only slightly worse, even when there are complicated confounding backgrounds. Also, the gap between the two procedures does not increase with more hidden layers. However, backpropagation reduces the training error much more quickly.
```

## Method

For the MNIST supervised experiment, the first ten pixels of each image are replaced by a one-hot representation of the label, and a network with four fully connected hidden layers of 2000 ReLUs is trained for 60 epochs for the $1.36\%$ test error and for 500 epochs with images jittered by up to two pixels in each direction for the $0.64\%$ test error. The CIFAR-10 networks have two or three hidden layers of 3072 ReLUs arranged as a $32\times32$ topographic map with three units per location and local receptive fields in the layer below, with 10 top-down inputs at the last hidden layer; the source compares Forward-Forward with a backpropagation baseline using local receptive fields. The MNIST feed-forward network is evaluated either with a single forward pass from a neutral label or by running the network with each of the 10 labels and accumulating the goodnesses of all but the first hidden layer over the labels; the CIFAR-10 networks are evaluated with a single forward pass or by running the network for 10 iterations with each of the 10 labels and accumulating the goodness over iterations 4 to 6.

## Remarks

- The source introduces Forward-Forward as working in relatively small networks containing a few million connections and says a subsequent paper will investigate scaling to much larger networks.
- The CIFAR-10 comparison uses weight decay for both methods; the source says Forward-Forward is slightly worse than backpropagation even with complicated backgrounds and does not name an optimizer or initialization in the passages used here.
- The source reports a preliminary recurrent version on MNIST reaching $1.31\%$ test error, and a version using hybrid negative images with four hidden layers of 2000 ReLUs reaching $1.37\%$ after 100 epochs, which the wiki does not list as separate results.
