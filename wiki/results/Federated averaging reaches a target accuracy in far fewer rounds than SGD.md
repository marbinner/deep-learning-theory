---
type: result
summary: On CIFAR-10 with a convolutional network, federated averaging reached 85 percent test accuracy in 2,000 communication rounds, where SGD on the whole training set needed 197,500 minibatch updates.
rigor: empirical
provenance: published
source: "[[mcmahan2017communication]]"
locator: "Section 3, CIFAR experiments"
review: draft
assumes: ["[[Federated averaging (definition)]]", "[[CIFAR-10]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [objective, initialization]
quantity: "[[Communication rounds]]"
about: "[[Local SGD and federated averaging]]"
---

On [[CIFAR-10]], with the convolutional network of the source — two convolutional layers followed by two fully connected layers, about $10^6$ parameters — [[Federated averaging (definition)|federated averaging]] at a client fraction $C = 0.1$, $E = 5$ local epochs and minibatch size $B = 50$ reached 85% test accuracy after 2,000 rounds of communication. Training the same architecture by SGD on the whole training set, at minibatch size 100, reached 86% test accuracy after 197,500 minibatch updates, and each of those updates is one communication round in the federated setting. The 50,000 training images were split over 100 clients, 500 each, in an IID partition.

```quote
For these experiments, we considered an additional baseline, standard SGD training on the full training set (no user partitioning), using minibatches of size 100. We achieved an 86% test accuracy after 197,500 minibatch updates (each minibatch update requires a communication round in the federated setting). FedAvg achieves a similar test accuracy of 85% after only 2,000 communication rounds.
```

## Method

The source trained the network of the TensorFlow CIFAR-10 tutorial, with images cropped to 24 by 24 and randomly flipped left to right, with contrast, brightness and whitening adjusted. The 50,000 training images were partitioned into 100 clients of 500 training images each, an IID partition because the dataset has no natural user partition. The baseline is SGD on the whole training set at minibatch size 100, and the federated runs use $C = 0.1$. The learning rate and a learning-rate decay were tuned separately for each algorithm, over a multiplicative grid, and the number of rounds to a target accuracy is read from the learning curve with linear interpolation between the recorded points.

## Remarks

- The source does not name the loss that it minimizes; the network ends in a linear transformation to logits, and the loss is not reported. It also does not report how the parameters were initialized. Both parts are therefore left unreported.
- The comparison is against SGD on the full training set, not against federated SGD, and it is at one point on each learning curve. The source reports 86% for the baseline and 85% for federated averaging, a difference of one percentage point at different numbers of rounds.
- The finding is one experiment on a dataset without a natural partition. It does not say that federated averaging reaches the same accuracy as SGD in general, and the source reports elsewhere that on a pathologically non-IID partition of MNIST the advantage over federated SGD is much smaller.
- The source's Table 3 gives 2,000 rounds for 85% accuracy against 99,000 minibatch updates for SGD, and its Section 3 also reports 85% after 2,000 rounds in the text quoted above; the two are the same run.
