---
type: result
summary: With 20% of CIFAR-10 labels randomized, the most forgotten examples are the noisy ones, no noisy example is unforgettable, and the same examples forget much more under the noisy label than under the true one.
rigor: empirical
provenance: published
source: "[[toneva2019empirical]]"
locator: "Section 4, Figure 3"
about: ["[[Example difficulty]]"]
assumes: ["[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[A ResNet18 with cutout on CIFAR-10 or CIFAR-100]]", "[[A ResNet18 classifier trained by stochastic gradient descent with Nesterov momentum and a divided learning rate]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, regime]
review: draft
---

On [[CIFAR-10]] with a ResNet18 trained by stochastic gradient descent, the labels of a random 20% of the training examples are changed once, before training; the source says "randomly change the labels" and does not say from what distribution the new labels are drawn. The distribution of [[Forgetting count|forgetting counts]] splits in two: the most forgotten examples are the ones whose labels were changed, no example with a noisy label is unforgettable, and comparing the same examples before and after their labels are changed, the noisy versions forget much more. The same holds for corrupted inputs: adding additive Gaussian pixel noise to 20% of the images produces a forgetting distribution that resembles the one under label noise.

```quote
We observe that the most forgotten examples are those with noisy labels and that no noisy examples are unforgettable. We also compare the forgetting events of the noisy examples to that of the same set of examples with original labels and observe a much higher degree of forgetting in the noisy case. [...] We observe that the forgetting distribution under pixel noise resembles the one under label noise.
```

## Method

The ResNet18 with cutout of the source's CIFAR-10 setup, cross-entropy loss, stochastic gradient descent with Nesterov momentum $0.9$; the source states no epoch count for this experiment. For the label experiment, the labels of 20% of the training examples are changed once before training, by a rule the source does not specify; the counts of the noisy and the clean examples are recorded through training and compared, and the same examples are also run with their original labels. For the pixel experiment, 20% of the images are corrupted by additive zero-mean Gaussian noise whose standard deviation is ten times the channel-wise data standard deviation, applied after the standard normalization that leaves the data at unit variance.

## Remarks

- The source reads the concentration of forgetting on the noisy examples as evidence that highly forgettable examples exhibit atypical class characteristics; that reading connects the count to the visual inspection of the most forgotten examples (a truck on a brown background, among others) and to the CIFAR-100 observation that its most forgotten examples are images that appear under multiple labels.
- The counts here are one run's; the source does not say how many seeds Figure 3 averages over.
