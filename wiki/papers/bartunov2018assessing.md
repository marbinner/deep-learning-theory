---
type: paper
title: "Assessing the Scalability of Biologically-Motivated Deep Learning Algorithms and Architectures"
authors: [Sergey Bartunov, Adam Santoro, Blake A. Richards, Luke Marris, Geoffrey E. Hinton, Timothy Lillicrap]
year: 2018
venue: "Advances in Neural Information Processing Systems 31 (NeurIPS 2018)"
arxiv: "1807.04587"
summary: Evaluates target propagation and feedback alignment on MNIST and CIFAR-10 in fully and locally connected networks and on ImageNet in a locally connected network; FA variants perform much worse than backpropagation on ImageNet.
review: draft
---

## What it shows

- Compares target-propagation variants and feedback-alignment variants with backpropagation on MNIST and CIFAR-10 in both fully connected and locally connected architectures without weight sharing, and on ImageNet in a locally connected architecture without weight sharing (Sections 2 and 3, Tables 1-3).
- Finds that many variants perform close to BP on MNIST and CIFAR-10, but that the gap is larger on CIFAR-10 locally connected networks and that FA struggles there (Section 3.2).
- Reports that on ImageNet FA reaches $93.08\%$ top-1 test error, against $71.43\%$ for BP and $63.93\%$ for a BP convolutional network (Table 2); all tested biologically motivated algorithms perform very poorly compared with BP.
- Reports that DFA could not be run on the ImageNet-scale network because keeping a large fully connected feedback matrix from the output to each layer exceeded the memory of a 16GB GPU (Section 3.3).

## Limits

The authors describe the evaluation as not exhaustive and say that better hyperparameter tuning or architectures might improve the biologically motivated algorithms, so the negative ImageNet results do not prove that target propagation cannot work. The architecture search was guided by target propagation rather than FA or DFA, DFA was not run at ImageNet scale because of memory, and all experiments use the paper's own training setup and resized images.
