---
type: paper
title: "Disentangling Linear Mode Connectivity"
authors: [Gül Sena Altıntaş, Gregor Bachmann, Lorenzo Noci, Thomas Hofmann]
year: 2023
arxiv: "2312.09832"
summary: Measures what decides whether two networks trained from one initialization with different SGD noise are linearly mode connected, isolating a one-hidden-layer ReLU MLP trained with SGD as the minimal connected model.
review: draft
---

## What it shows

- Starts from logistic regression, for which the barrier is near zero for every data set, batch size and optimizer tried, and shows that linear networks of up to 8 layers stay connected under SGD with momentum while Adam breaks the connectivity at a high learning rate (Tables 1 and 2).
- Adopts the one-hidden-layer ReLU MLP trained with SGD as the minimal model at which linear mode connectivity is robust, and varies one factor at a time around it.
- Finds that warmup reduces the barrier, that weight sharing (a convolution or a single attention layer) breaks it while locality alone (a locally connected layer) preserves it, and that the barrier grows with data-set complexity from MNIST to TinyImageNet when it is normalized by the endpoint accuracy (Sections 3 and 4).
- Reports that varying the batch size, momentum, weight decay or the learning-rate schedule does not change the behaviour in its preliminary experiments (Appendix C).

## Limits

The study is empirical: the barriers are measurements on the architectures and settings tried, not theorems. The interventions are made inside the one-hidden-layer model, and the correspondence between the MLP and the convolution is established through sparsity and weight tying (Appendix D). The paper does not give a theory of why weight sharing or Adam break connectivity, and offers its minimal model as a guide for theoretical work.
