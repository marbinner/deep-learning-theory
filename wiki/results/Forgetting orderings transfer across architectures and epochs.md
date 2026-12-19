---
type: result
summary: On CIFAR-10, the ranking of examples by forgetting count stabilizes after about 75 epochs of a 200-epoch run, and the unforgettable examples of a simpler convolutional network largely agree with the ResNet18's.
rigor: empirical
provenance: published
source: "[[toneva2019empirical]]"
locator: "Section 6, Figure 7, Appendix 10 (Figure 10)"
about: ["[[Example difficulty]]", "[[Learning curves after data selection]]"]
assumes: ["[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[A ResNet18 with cutout on CIFAR-10 or CIFAR-100]]", "[[The Section 6 convolutional classifier with two convolutional and two fully connected layers, on CIFAR-10]]", "[[A ResNet18 classifier trained by stochastic gradient descent with Nesterov momentum and a divided learning rate]]", "[[A WideResNet-28-10 trained by Adam at a fixed learning rate]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, regime]
review: draft
---

On [[CIFAR-10]], the ordering of the training examples by [[Forgetting count|forgetting count]] is very stable after 75 epochs of a 200-epoch run. The Spearman rank correlation between the ordering at the end of that run and the ordering after fewer epochs is high from about 75 epochs on, and 25 epochs already give a good correlation; in the precision-recall diagrams of the source's Appendix 10 the unforgettable examples are retrieved with high precision and recall after 50 epochs. A simpler network — two convolutional layers followed by two fully connected ones — produces an ordering whose unforgettable examples largely agree, in a precision-recall sense, with those of the ResNet18; and a WideResNet-28-10 trained on truncated CIFAR-10 sets selected by the ResNet18's ordering still performs near optimally with 30% of the dataset removed, so the ordering transfers to an architecture it was not computed on; the source states no training duration for that run.

```quote
As seen in Fig. 7 (Left), the ordering is very stable after $75$ epochs, and we found a reasonable number of epochs to get a good correlation to be 25 [...] We see a reasonably strong agreement between the unforgettable examples of the convolutional neural network and the ones of the ResNet18. [...] the network still performs near optimally with $30\%$ of the dataset removed.
```

## Method

The base run is the ResNet18 with cutout of the source's CIFAR-10 setup, 200 epochs, cross-entropy loss, stochastic gradient descent with Nesterov momentum — the 200 epochs the source states for its CIFAR-10 runs at lines 189, 678 and 680. The ordering at each earlier epoch is compared with the final one by Spearman correlation (Section 6, Figure 7 Left), and the unforgettable examples of the ResNet18, of the Section 6 two-convolutional-two-fully-connected network (Figure 7 Middle) and, over 25, 50 and 75 epochs, of the ResNet18 itself (Appendix 10, Figure 10) by precision and recall. The WideResNet-28-10 is trained with Adam at learning rate $0.001$ on the subset the ResNet18 ordering selects, and Figure 7 Right plots its generalization performance against the fraction of the dataset removed. The source states no training rule for the Section 6 network (lines 668-674 give rules only for the MNIST networks, the ResNet18 and the WideResNet), so its algorithm is unrecorded.

## Remarks

- The transfer is measured on one dataset and between the three architectures of the source's CIFAR-10 transfer experiments — the ResNet18, the Section 6 network of two convolutional and two fully connected layers, and the WideResNet-28-10; the MNIST network takes no part in any transfer measurement. The source's conclusion reads the stability of the forgetting statistics as suggesting that they uncover intrinsic properties of the data rather than idiosyncrasies of the training schemes (line 195).
- The source motivates the transfer by cost: on one Titan X GPU the ResNet18 takes 2 hours to train and the WideResNet 8, so estimating the forgetting statistics of the WideResNet through the ResNet18 can save up to six hours of training time, if the estimate is accurate.
- On [[Learning curves after data selection]]: On [[CIFAR-10]], the forgetting-count ordering computed by a ResNet18 trained by SGD — the run the paper prices at 2 hours of training, against 8 for a full WideResNet run — selects a subset on which a WideResNet-28-10, trained with Adam, still performs near optimally with 30% of the dataset removed, and the unforgettable examples of a two-convolutional-two-fully-connected network largely agree with the ResNet18's: a measured case, on that dataset, in which a subset selected by one architecture supports near-optimal learning on a differently trained network, the source stating no training duration for that run. The source closes with "This opens up promising avenues of computing forgetting statistics with smaller architectures" (line 191) and measures no learning-curve exponent and charges no selection compute, so this result is listed on that page as the measured case its transfer question names, and not as an answer to it.
