---
type: paper
title: "Does Knowledge Distillation Really Work?"
authors: [Samuel Stanton, Pavel Izmailov, Polina Kirichenko, Alexander A. Alemi, Andrew Gordon Wilson]
year: 2021
venue: "Advances in Neural Information Processing Systems 34 (NeurIPS 2021)"
arxiv: "2106.05945"
summary: Measures how closely a distilled student matches its teacher on modern architectures, and finds a large gap in fidelity that persists on the distillation data itself and is not closed by more data, more capacity or longer training.
review: draft
---

## What it shows

- Distillation usually improves a student's generalization, but the student's predictions stay far from the teacher's even when the student has the capacity to match it.
- The gap is not only a lack of distillation data: enlarging the distillation set, by data augmentation or generated samples, improves agreement only modestly.
- The student does not even match the teacher on the data it is trained on: agreement on the distillation set falls below 85% for a ResNet-20 self-distilled on CIFAR-100, and training longer with SGD or switching to Adam does not close it.
- In self-distillation, better fidelity can go with worse test accuracy, because the student's improvement comes partly from not matching the teacher; when the teacher is an ensemble, improvements in fidelity translate into improvements in generalization.

## Limits

The measurements are on image classification — a 5-layer LeNet on MNIST and EMNIST, ResNet-20 and ResNet-56 networks on CIFAR-100, and ResNet-50 networks on ImageNet — with LSTM text classification on IMDB in the appendix. The paper offers no theorem; its claim that optimization, rather than identifiability, is the main obstacle is supported by experiments, including one that initializes the student at a convex combination of teacher and random weights.
