---
type: result
summary: On LeNet-300-100 for MNIST and Conv-2/4/6 for CIFAR-10, iterative magnitude pruning with resetting finds winning tickets at 10-20% of the original size that train as fast and reach equal or higher test accuracy.
rigor: empirical
provenance: published
source: "[[frankle2019lottery]]"
locator: "Sections 2 to 4"
uses: ["[[Iterative magnitude pruning]]", "[[Winning ticket]]"]
supports: ["[[Every dense network contains a winning ticket]]"]
about: ["[[Lottery ticket hypothesis]]"]
review: draft
---

On LeNet-300-100 for MNIST and Conv-2, Conv-4 and Conv-6 for CIFAR-10, [[Iterative magnitude pruning|iterative magnitude pruning]] with resetting finds [[Winning ticket|winning tickets]] at 10–20% of the original weights or less. In LeNet the fastest early-stopping time occurs at $P_\mu = 21.1\%$, 38% earlier than the dense network, and test accuracy improves by more than 0.3 percentage points at $P_\mu = 13.5\%$; at $P_\mu = 3.6\%$ the ticket returns to the dense network's performance. In the convolutional networks the tickets reach minimum validation loss up to 3.5 times faster and test accuracy up to 3.5 percentage points higher. At the final training iteration, training accuracy is about 100% for $P_\mu \ge 2\%$, so the higher test accuracy is a smaller gap between training and test accuracy.

For VGG-19 on CIFAR-10, the same procedure at the higher learning rate does not find winning tickets, and at a lower learning rate its subnetworks stay within 1 percentage point of the dense network without matching it; learning rate warmup makes it possible to find winning tickets. For ResNet-18, it finds winning tickets at a lower learning rate but not at the higher one; with warmup at a lower learning rate the tickets reach the accuracy of the dense network trained at the higher rate.

## Method

The networks are LeNet-300-100 with 266,000 weights, Conv-2, Conv-4 and Conv-6 with two, four and six convolutional layers followed by two fully connected layers, and a VGG-19 adapted for CIFAR-10 and a ResNet-18 for CIFAR-10. The fully connected networks are trained with Adam, and the convolutional networks with Adam or SGD with momentum. The CIFAR-10 experiments use a 5,000-example validation set taken from the 50,000 training examples. Each winning ticket is the average of five trials, and each random reinitialization is the average of fifteen. The source measures learning speed by the iteration of minimum validation loss.

## Remarks

The source reports that winning tickets can also reach higher test accuracy than the dense network at the final training iteration, not only at early stopping. It attributes this to a smaller gap between training and test accuracy, pointing to improved generalization.
