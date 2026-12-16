---
type: assumption
summary: A fully connected network with four hidden layers of 2000 rectified linear units each, with the first ten pixels replaced by the label.
axis: architecture
source: "[[hinton2022forward]]"
locator: "Section 3.3"
review: draft
---

The MNIST supervised experiment uses a fully connected network with four hidden layers, each containing $2000$ rectified linear units, with the first ten pixels of each image replaced by a one-hot representation of the label.

```quote
MNIST images contain a black border to make life easy for convolutional neural nets. If we replace the first 10 pixels by a one of N representation of the label, it is very easy to display what the first hidden layer learns. A network with 4 hidden layers each containing 2000 ReLUs and full connectivity between layers gets 1.36% test errors on MNIST after 60 epochs. Backpropagation takes about 20 epochs to get similar test performance. Doubling the learning rate of FF and training for 40 epochs instead of 60 gives a slightly worse test error of 1.46% instead of 1.36%.
```

## Remarks

The scalar $2000$ records the width of each hidden layer; the input representation replaces the first ten pixels of the image with a one-hot label, as the source describes.
