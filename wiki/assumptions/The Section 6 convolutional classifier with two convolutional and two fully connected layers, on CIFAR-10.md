---
type: assumption
summary: The classifier of two convolutional and two fully connected layers the source's Section 6 transfer experiment trains on CIFAR-10, the simpler network whose ordering is compared with the ResNet18's.
axis: architecture
source: "[[toneva2019empirical]]"
locator: "Section 6, Appendix 9"
review: draft
---

The network is a first convolutional layer with 5 by 5 filters and 6 feature maps, a 2 by 2 max pooling layer, a second convolutional layer with 5 by 5 filters and 16 feature maps, a first fully connected layer of 120 hidden units, a second fully connected layer of 84 hidden units and an output layer of 10 logits. The source uses it on [[CIFAR-10]] to compute an ordering of the training examples by forgetting count, and compares its unforgettable examples, in precision and recall, with the ResNet18's (Figure 7 Middle).

```quote
The convolutional architecture used in Section 6 is the following: [...] a first convolutional layer with 5 by 5 filters and 6 feature maps, [...] a 2 by 2 max pooling layer [...] a second convolutional layer with 5 by 5 filters and 16 feature maps, a first fully connected layer with 120 hidden units, a second fully connected layer with 84 hidden units, the output layer, with 10 logits, one for each class.
```

## Remarks

- The source states no training rule for this network (lines 668-674 give rules only for the MNIST networks, the ResNet18 and the WideResNet), so this note names the function class and not an optimizer; the run's algorithm is unreported in [[Forgetting orderings transfer across architectures and epochs]].
- This is not the MNIST network of [[A convolutional classifier with two convolutional layers and one fully connected layer, on MNIST or permuted MNIST]]: it has 6 then 16 feature maps, a pooling layer and two fully connected layers of 120 and 84 units, and the source specifies it separately in its Appendix 9.
- The comparison it takes part in is between the orderings of this network and of the ResNet18 of [[A ResNet18 with cutout on CIFAR-10 or CIFAR-100]] ([[Forgetting orderings transfer across architectures and epochs]]).