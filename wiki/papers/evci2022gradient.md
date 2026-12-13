---
type: paper
title: "Gradient Flow in Sparse Neural Networks and How Lottery Tickets Win"
authors: [Utku Evci, Yani A. Ioannou, Cem Keskin, Yann Dauphin]
year: 2022
venue: "Proceedings of the AAAI Conference on Artificial Intelligence 36(6), 6577–6586"
arxiv: "2010.03533"
doi: 10.1609/aaai.v36i6.20611
summary: Measures gradient flow in sparse networks at initialization and during training, and finds that lottery tickets have poor gradient flow yet retrain to the basin and the function of the pruning solution they were derived from.
review: draft
---

## What it shows

- Shows that the common initialization of an unstructured sparse network, which scales each layer's weights as in a dense network, makes the signal vanish because the fan-in of a unit differs from its neighbours'; proposes a sparsity-aware initialization whose variance per weight is set by that unit's own fan-in, and measures improved gradient flow at initialization and better generalization for networks without BatchNorm.
- Measures the gradient flow of lottery tickets at initialization and early in training and finds it poor, like that of a randomly initialized sparse network, while the lottery tickets still converge much faster than sparse training from scratch.
- Finds that lottery-ticket initializations start closer to the pruning solution they were derived from than random initializations do, that trained lottery-ticket solutions end up in the basin of that pruning solution, linearly connected to it, and highly similar to it in function space, while solutions from random initializations are not (LeNet5 on MNIST at 95% sparsity and ResNet-50 on ImageNet-2012 at 80% sparsity).
- Attributes the success of lottery tickets to this relationship to the pruning solution: the paper suggests their success "may be due to the underlying pruning algorithm (and transfer learning) rather than LT initializations themselves" (Section 4.3).
- Shows that dynamic sparse training methods that update the mask during training increase the gradient norm and create larger negative Hessian eigenvalues, which the authors take to be the main factor of their improved generalization.

## Limits

- The study covers image classification on three networks and three datasets (LeNet5 on MNIST, VGG16 and ResNet-50 on ImageNet-2012); it does not test language models or other modalities.
- The claim that dynamic sparse training works through gradient flow and Hessian spectrum is left as a hypothesis: the paper says it leaves verifying it as future work (Section 4.2).
- The similarity of lottery-ticket solutions to the pruning solution is measured at one sparsity level per network, and the linear-path evidence is about basins, not about learned functions being identical.