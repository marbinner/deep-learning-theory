---
type: paper
title: "Dimensionality compression and expansion in Deep Neural Networks"
authors: [Stefano Recanatesi, Matthew Farrell, Madhu S. Advani, Timothy Moore, Guillaume Lajoie, Eric Shea-Brown]
year: 2019
venue: "arXiv preprint arXiv:1906.00443"
arxiv: "1906.00443"
summary: Measures the intrinsic dimensionality of trained classifiers, finding that early layers expand and late layers compress it, and derives an effective regularizer from SGD noise that compresses task-irrelevant directions.
review: draft
---

## What it shows

- In a DeepNet trained on Fashion-MNIST and a ResNet trained on CIFAR-10 and CIFAR-100, the intrinsic dimensionality of the representation manifolds is of the order of ten against thousands of neurons per layer, and evolves through depth in two phases: early layers expand the dimensionality of the representations and final layers compress it (Sections 3 and 6).
- Compared with untrained networks, training slightly increases the local dimensionality in initial layers and significantly decreases it in final ones (Section 4, Figure 2).
- ReLU nonlinearities increase the dimensionality of their inputs by a factor measured at $1.16 \pm 0.19$ across network instances and classes; dimensionality compression is driven primarily by the weight matrix before the nonlinearity (Section 3).
- Doubling the width of every layer of the DeepNet changes the dimensionality of its representations only slightly, and training a ResNet on CIFAR-100 in place of CIFAR-10 does not significantly increase the layers' manifold dimensionality: the dimensions are driven by task demands rather than by the number of neurons (Section 5).
- For a two-layer network trained with SGD on the mean squared error, modelling the mini-batch noise as isotropic Gaussian noise of variance $\sigma^2$ on the readout weights gives an effective loss equal to the task loss plus a regularizer: the noise times the trace of the Gram matrix of the hidden representations; the penalty shrinks the components of the representation orthogonal to the span of the readout, and for linear activations the closed-form minimizer has no component outside that span (Section 5, equations 3 to 5).
- Injecting noise into the feedforward connections during training, or decreasing the batch size, makes the dimensionality reduction through layers more pronounced, as the theory predicts (Section 5, Figure 3b).

## Limits

- The claim that low-dimensional representations aid generalization is not a proved result of the paper: it says that formal theoretical links between the dimensionality of representations and generalization "have not been explicitly established" (Section 5).
- The dimensionality is estimated by local and global intrinsic-dimensionality estimators (the methods of the references 16 and 22), and the paper reports that linear methods such as PCA are "largely overestimating the dataset dimensionality" (Section 2).
- The compression analysis is for a two-layer network with Gaussian noise added to the readout weights as a model of SGD noise; the extension to deep networks is a hypothesis supported by simulations of a 7-layer fully connected network (Section 5).
- The two networks were trained with a fixed learning-rate schedule for 100 epochs on two image classification datasets; the setting of the measurements is image classification (Section 2).