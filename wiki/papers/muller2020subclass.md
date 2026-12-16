---
type: paper
title: "Subclass Distillation"
authors: [Rafael Müller, Simon Kornblith, Geoffrey Hinton]
year: 2020
venue: "arXiv preprint"
arxiv: "2002.03936"
summary: Forces a teacher to divide each class into invented subclasses and distills the subclass probabilities; on a binary CIFAR-10 task the subclass student reaches 91.4%, above the ten-label student at 91.3% and the binary one at 89.1%.
review: draft
---

## What it shows

- When a dataset has few classes, the teacher's output distribution carries little information per example; forcing the teacher to divide each class into several subclasses it invents during training and distilling the subclass probabilities transfers more, because the information the hard labels carry is logarithmic in the number of outputs while the information about how the teacher generalizes is linear in it, provided the distillation uses the logits or a cross-entropy at high temperature (Section 2).
- On CIFAR-2x5, a binary grouping of CIFAR-10 classes, a ResNet-20 teacher trained with binary labels and a subclass head with an auxiliary loss discovers subclasses that mostly correspond to the original CIFAR-10 classes (64.6% ten-class accuracy from binary supervision, against 57.6% for fully unsupervised clustering), and an AlexNet student distilled on those subclasses reaches 91.4% binary accuracy, above both a student trained with the ten true labels (91.3%) and one trained on binary labels (89.1%): the paper says the student "can completely recover the 2.2% gap between the models trained with hard targets on CIFAR-10 and CIFAR-2x5 without ever seeing the 'true' subclass labels" (Sections 4.1.1 and 4.1.2, Tables 1 and 2).
- On MNIST-2x5, a student trained only on the teacher's intra-class relative subclass probabilities, never shown a binary label, learns to predict the binary label with 2.06% error; the paper calls this analogous to the experiment in which Hinton et al. omit a digit from the transfer set and the distilled model classifies it anyway (Section 4.4).
- On Criteo click prediction, subclass distillation trains faster than distillation and outperforms it when the transfer set is reduced to 10% of the data (Section 4.3).

## Limits

- Every result is an experiment on one architecture pair per dataset (ResNet-20 teacher, AlexNet student on CIFAR and CelebA; a convolutional teacher and a two-hidden-layer student on MNIST-2x5; a five-layer fully connected teacher and a one-hidden-layer student on Criteo), with an auxiliary loss whose temperature the paper states per dataset (2.0 on CIFAR-2x5 and Criteo, 1.0 on MNIST-2x5, one of 0.001, 0.1, 2.0 on CelebA) and which on Criteo is multiplied by 0.1 before being added to the cross-entropy on the hard labels; the strength of the auxiliary loss is not stated for the CIFAR and MNIST runs (Appendix A); no theorem is proved.
- The gain over conventional distillation is small where the transfer set is large: on Criteo at full size both reach 71.6% (Section 4.3). The paper attributes the advantage of subclass distillation to more bits per training example (Sections 4.1.3, 4.3 and Fig. 6). Section 4.3 describes the Criteo teacher as a 5-layer fully connected network while Appendix A says 4 layers.