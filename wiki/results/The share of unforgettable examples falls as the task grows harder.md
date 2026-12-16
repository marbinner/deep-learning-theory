---
type: result
summary: On MNIST, permuted MNIST and CIFAR-10, the examples that five seeds never forget are 91.7%, 75.3% and 31.3% of the training sets, and 7.62% of CIFAR-100, so the share of unforgettable examples falls as the task grows harder.
rigor: empirical
provenance: published
source: "[[toneva2019empirical]]"
locator: "Section 4, Figure 1; Section 15, Figure 16"
about: ["[[Example difficulty]]"]
assumes: ["[[MNIST]]", "[[Permuted MNIST]]", "[[CIFAR-10]]", "[[CIFAR-100]]", "[[Cross-entropy loss]]", "[[A convolutional classifier with two convolutional layers and one fully connected layer, on MNIST or permuted MNIST]]", "[[A ResNet18 with cutout on CIFAR-10 or CIFAR-100]]", "[[A two-convolutional-layer classifier trained by stochastic gradient descent with momentum and dropout]]", "[[A ResNet18 classifier trained by stochastic gradient descent with Nesterov momentum and a divided learning rate]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, regime]
review: draft
---

Train a classifying network on one of [[MNIST]], on [[Permuted MNIST]] and on [[CIFAR-10]], minimizing the [[Cross-entropy loss]] by stochastic gradient descent, and count the [[Forgetting count|forgetting events]] of every training example over five random seeds. The examples that all five seeds never forget after learning them are 55,012 of MNIST (91.7%), 45,181 of permuted MNIST (75.3%) and 15,628 of CIFAR-10 (31.3%): the forgetting counts form a distribution with a large peak at zero and a long tail, and the share of the peak falls as the task grows harder. The same count on [[CIFAR-100]], the hardest dataset of the four, is 3,809 examples (7.62%).

```quote
There are $55{,}012$, $45{,}181$ and $15{,}628$ unforgettable examples common across $5$ seeds, they represent respectively $91.7\%$, $75.3\%$, and $31.3\%$ of the corresponding training sets. [...] There are $3809$ unforgettable examples ($7.62\%$ of the training set). CIFAR-100 is the hardest to classify out all of the presented datasets and exhibits the highest percentage of forgetting events.
```

## Method

Each dataset is trained to a test error comparable with the state of the art of its time: MNIST and permuted MNIST with a network of two convolutional layers and one fully connected layer, trained by stochastic gradient descent with momentum $0.5$, learning rate $0.01$ and dropout, reaching 0.8% test error; CIFAR-10 with a ResNet18 with cutout, trained by stochastic gradient descent with Nesterov momentum $0.9$ and a learning rate divided by five at epochs 60, 120 and 160, reaching 3.99% test error. Forgetting events are counted at every presentation of an example in a minibatch; the source states no epoch count for these runs, and the unforgettable examples are those common to five seeds. CIFAR-100 uses the same ResNet18 setup; its count is reported in the paper's Appendix 15.

## Remarks

- The source reads the fall of the share as a correlation between the forgetting statistics and the intrinsic dimension of the learning problem, after [[li2018measuring]]; that reading is the paper's, not a measurement on this page.
- An example that is never correctly classified does not count as unforgettable, so the peak at zero is the examples that are learnt early and kept, not the examples that are never learnt.
- The histogram of one seed is Figure 1 of the source; the CIFAR-100 numbers are in its Appendix 15, Figure 16.
