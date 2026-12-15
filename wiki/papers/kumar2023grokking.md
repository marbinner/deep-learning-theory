---
type: paper
title: "Grokking as the Transition from Lazy to Rich Training Dynamics"
authors: [Tanishq Kumar, Blake Bordelon, Samuel J. Gershman, Cengiz Pehlevan]
year: 2023
venue: ICLR 2024
arxiv: "2310.06110"
summary: Argues that grokking arises when a network first fits the data in the lazy kernel regime and later learns features that generalize, with experiments that control the transition.
review: draft
---

## What it shows

- Gives examples of grokking with no weight decay, in which the parameter norm rises during training, so that explanations based on a decreasing norm do not cover them.
- Derives a test-loss decomposition for polynomial regression with a two-layer perceptron, and shows how a scale parameter that makes training lazy, and the alignment of the initial kernel with the target, control the delay.
- Reports [[Grokking as delayed feature learning from a lazy start]]: increasing laziness lengthens the delay between the fall of the training loss and that of the test loss, and reducing the initial kernel alignment can induce grokking where the model would otherwise generalize immediately.
- Reproduces the effect on MNIST and on a one-layer transformer on modular addition by changing only the output scale, and gives a method that, given arbitrary training inputs, constructs labels from an eigenvector of the initial NTK that can generate grokking for a suitable intermediate index and amount of data.

## Limits

The paper does not give a sharp characterization of the sample size or training time at which the transition happens, and the authors say the dynamics of adaptive optimizers remain poorly understood. The toy analysis is for a specific polynomial target and does not apply unchanged to the transformer.
