---
type: result
summary: On LeNet-300-100 for MNIST and Conv-2/4/6 for CIFAR-10, iterative magnitude pruning with resetting finds winning tickets at 10-20% of the original size or less that train in no more iterations and reach equal or higher test accuracy.
rigor: empirical
provenance: published
source: "[[frankle2019lottery]]"
locator: "Sections 2 to 4"
uses: ["[[Iterative magnitude pruning]]", "[[Winning ticket]]"]
supports: ["[[Every dense network contains a winning ticket]]"]
about: ["[[Lottery ticket hypothesis]]"]
review: draft
---

On LeNet-300-100 for MNIST and Conv-2, Conv-4 and Conv-6 for CIFAR-10, [[Iterative magnitude pruning|iterative magnitude pruning]] with resetting finds [[Winning ticket|winning tickets]] at 10–20% of the original weights or less. In LeNet the fastest early-stopping time occurs at $P_\mu = 21.1\%$, 38% earlier than the dense network, and test accuracy improves by more than 0.3 percentage points at $P_\mu = 13.5\%$; at $P_\mu = 3.6\%$ the ticket returns to the dense network's performance. In the convolutional networks, the tickets reach minimum validation loss at best 3.5 times faster (Conv-2 at $P_\mu = 8.8\%$, Conv-4 at $P_\mu = 9.2\%$; 2.5 times for Conv-6 at $P_\mu = 15.1\%$) and test accuracy at best 3.4 percentage points higher (Conv-2 at $P_\mu = 4.6\%$), 3.5 (Conv-4 at $P_\mu = 11.1\%$) and 3.3 (Conv-6 at $P_\mu = 26.4\%$). At the final training iteration the tickets' training accuracy reaches 100% for nearly all of them in LeNet at iteration 50,000, and for all of them at $P_\mu \ge 2\%$ at the final iteration of the convolutional networks, so the higher test accuracy is a smaller gap between training and test accuracy.

For VGG-19 on CIFAR-10, the same procedure at the higher learning rate does not find winning tickets, and at a lower learning rate its subnetworks stay within 1 percentage point of the dense network without matching it; learning rate warmup makes it possible to find winning tickets. For ResNet-18, it finds winning tickets at a lower learning rate but not at the higher one; with warmup at a lower learning rate the tickets reach the accuracy of the dense network trained at the higher rate.

```quote
The winning tickets learn faster as $P_{m}$ decreases from 100% to 21%, at which point
early-stopping occurs $38\%$ earlier than for the original network. Further pruning causes
learning to slow, returning to the early-stopping performance of the original network when $P_{m}=3.6\%$.
Test accuracy increases with pruning, improving by more than 0.3 percentage points when $P_{m}=13.5\%$; after this point, accuracy decreases, returning to the level of the original network when $P_{m}=3.6\%$.
[...]
Winning tickets reach minimum validation loss at best 3.5x faster for Conv-2 ($P_{m}=8.8\%$), 3.5x for Conv-4 ($P_{m}=9.2\%$), and
2.5x for Conv-6 ($P_{m}=15.1\%$). Test accuracy improves at best 3.4 percentage points for Conv-2 ($P_{m}=4.6\%$), 3.5
for Conv-4 ($P_{m}=11.1\%$), and 3.3 for Conv-6 ($P_{m}=26.4\%$).
[...]
The winning tickets we find are 10-20% (or less) of the size of the original network (smaller size).
Down to that size,
they meet or exceed the original network’s test accuracy (commensurate accuracy) in at most the same number of iterations (commensurate training time).
```

## Method

The networks are LeNet-300-100 with 266,000 weights, Conv-2, Conv-4 and Conv-6 with two, four and six convolutional layers followed by two fully connected layers, and a VGG-19 adapted for CIFAR-10 and a ResNet-18 for CIFAR-10. LeNet and Conv-2, Conv-4 and Conv-6 are trained with Adam; VGG-19 and ResNet-18 are trained with SGD with momentum. The CIFAR-10 experiments use a 5,000-example validation set taken from the 50,000 training examples. Each winning ticket is the average of five trials, and each random reinitialization is the average of fifteen. The source measures learning speed by the iteration of minimum validation loss.

## Remarks

The source reports that winning tickets can also reach higher test accuracy than the dense network at the final training iteration, not only at early stopping. It attributes this to a smaller gap between training and test accuracy, pointing to improved generalization (Section 2; Section 3).
