---
type: result
summary: On MNIST, more local computation cut the communication rounds to a target accuracy by 35 to 46 times on an IID partition of the clients and by 2.8 to 3.7 times on a pathological non-IID partition.
rigor: empirical
provenance: published
source: "[[mcmahan2017communication]]"
locator: "Section 3, Increasing computation per client"
review: draft
assumes: ["[[Federated averaging (definition)]]", "[[MNIST]]"]
architectures: ["[[Convolutional networks]]", "[[Multilayer perceptron]]"]
unreported: [objective, initialization]
quantity: "[[Communication rounds]]"
about: "[[Local SGD and federated averaging]]"
---

On [[MNIST]], with 100 clients, increasing the local computation of each client reduced the number of communication rounds needed to reach the target test accuracy by a factor of 46 for the two-layer perceptron and 35 for the convolutional network when the clients held IID samples. When the same data were partitioned pathologically non-IID, so that most clients held examples of only two digits, the same increase reduced the rounds by a factor between 2.8 and 3.7.

```quote
For the IID partition of the MNIST data, using more computation per client decreases the number of rounds to reach the target accuracy by $35\times$ for the CNN and $46\times$ for the 2NN (see Table 4 in Appendix A for details for the 2NN). The speedups for the pathologically partitioned non-IID data are smaller, but still substantial ($2.8$ – $3.7\times$).
```

## Method

The source partitioned the 60,000 MNIST training images over 100 clients in two ways. In the IID partition the images were shuffled and each client received 600; in the non-IID partition the images were sorted by digit, cut into 200 shards of 300, and each client received two shards, so most clients held examples of only two digits. The models are a two-layer perceptron with 200 units per layer and a convolutional network with two 5 by 5 convolution layers; the target test accuracy is 97% for the former and 99% for the latter. The number of rounds is read from a learning curve made monotone by taking the best accuracy so far, with linear interpolation to the target, and the learning rate was tuned for each setting over a multiplicative grid. The comparison is between federated averaging at different numbers of local epochs and local batch sizes, and the federated SGD baseline at one local step per round.

## Remarks

- The objective and the initialization are not reported by the source and are left unreported here.
- The speedups are measured against federated SGD at one step per round, not against SGD on the whole training set. The CIFAR-10 experiment of the same paper makes the comparison against SGD on the whole training set instead.
- A factor of 2.8 to 3.7 is still a reduction, and the source calls the non-IID result strong evidence for the robustness of the method; the finding is that the reduction is smaller, not that it vanishes.
