---
type: paper
title: "ImageNet Classification with Deep Convolutional Neural Networks"
authors: [Alex Krizhevsky, Ilya Sutskever, Geoffrey E. Hinton]
year: 2012
venue: "Advances in Neural Information Processing Systems 25 (NIPS 2012)"
url: "https://papers.nips.cc/paper_files/paper/2012/hash/c399862d3b9d6b76c8436e924a68c45b-Abstract.html"
aliases: [AlexNet, "Krizhevsky et al. 2012"]
summary: Trains a deep convolutional network on ImageNet, reporting a top-5 test error of 17.0% on ILSVRC-2010 and of 15.3% with an ensemble on ILSVRC-2012, and applies local response normalization.
review: draft
---

## What it shows

- The network has five convolutional layers and three fully connected layers, about 60 million parameters, and classifies the 1000 classes of ILSVRC; it reaches top-1 and top-5 test error rates of 37.5% and 17.0% on ILSVRC-2010, and an ensemble of seven similar networks reaches a top-5 test error rate of 15.3% on ILSVRC-2012 (Abstract; Sections 3 and 6).
- It applies the rectified linear unit after every convolutional and fully connected layer, and reports that networks with it train several times faster than equivalent networks with saturating nonlinearities on CIFAR-10 (Section 3.1).
- It applies a local response normalization that divides the activity of each kernel at a spatial position by a power of the sum of the squared activities of its neighbouring kernels at the same position, with the constants chosen on a validation set (Section 3.3).
- It reports that response normalization reduces its top-1 and top-5 error rates by 1.4% and 1.2%, and that a four-layer CNN on CIFAR-10 reaches a 13% test error rate without it and 11% with it (Section 3.3).
- It trains on two GPUs with stochastic gradient descent, a batch size of 128, momentum 0.9 and weight decay 0.0005, initializing the weights from a zero-mean Gaussian with standard deviation 0.01, and uses data augmentation and dropout to reduce overfitting in the fully connected layers (Sections 4 and 5).

## Limits

- The error rates are on the ILSVRC versions of ImageNet, and the comparison of response normalization is a difference of error rates in this network and in one four-layer CIFAR-10 network (Section 3.3).
- The paper reports no comparison of response normalization with another normalization scheme; it remarks only that its scheme resembles the local contrast normalization of Jarrett et al. (Section 3.3).
- The paper states that the network's size is limited mainly by the memory of the GPUs available and by the training time its authors were willing to tolerate, and that its results improved as the network was made larger and trained longer (Sections 1 and 7).