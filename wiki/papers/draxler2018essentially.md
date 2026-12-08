---
type: paper
title: "Essentially No Barriers in Neural Network Energy Landscape"
authors: [Felix Draxler, Kambis Veschgini, Manfred Salmhofer, Fred A. Hamprecht]
year: 2018
venue: "Proceedings of the 35th International Conference on Machine Learning, PMLR 80:1309-1318"
arxiv: "1803.00885"
summary: Constructs minimum energy paths between independently trained minima with AutoNEB and finds that the loss barriers between them are essentially absent in deep networks on CIFAR-10 and CIFAR-100.
review: draft
---

## What it shows

- Defines the minimum energy path between two parameter vectors as the continuous path with the lowest maximum loss, and approximates it with the Automated Nudged Elastic Band (AutoNEB) algorithm, adapted from molecular statistical mechanics (Section 3).
- For ten minima per architecture, obtained from multiple random initializations, it connects pairs of minima of basic CNNs, ResNets and DenseNets on CIFAR-10 and CIFAR-100. The highest loss along the paths is close to the loss at the minima, and the barriers become smaller as the networks become deeper and wider (Sections 4.3 and 5).
- The maximum training loss along a path is at most eight times the training loss at the minima, and for the deep residual and DenseNet architectures it is close to the minima on the scale of the training loss (Appendix B).
- The test error rises by at most 0.5 percentage points on CIFAR-10 and 2.2 points on CIFAR-100 for the deep architectures, compared with the minima (Section 4.3).
- The paths follow simple, smooth trajectories and are between 50% and 2.5 times longer than the straight line between the minima (Section 4.4).
- Offers two qualitative explanations, both requiring spare capacity: resilience, in which a change in one parameter is absorbed by the others (Section 5.1), and redundancy, illustrated by exchanging two hidden units of an XOR network through an added helper unit (Section 5.2).

## Limits

The paper gives no formal characterization of the regime in which the barriers vanish; the authors say so explicitly in Section 5. The paths are numerical upper bounds from a heuristic that can stop at a local minimum energy path, and the method costs about as much as training the network once (Section 3.2). The experiments are on CIFAR-10 and CIFAR-100 only, and the two explanations are qualitative arguments, not theorems.
