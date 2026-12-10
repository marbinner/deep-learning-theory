---
type: paper
title: "Visualizing the Loss Landscape of Neural Nets"
authors: [Hao Li, Zheng Xu, Gavin Taylor, Christoph Studer, Tom Goldstein]
year: 2018
venue: "Advances in Neural Information Processing Systems 31 (NeurIPS 2018)"
arxiv: "1712.09913"
summary: Draws low-dimensional sections of the loss surface of a trained network along the directions to other minima, and reports that a residual network has a smoother surface on these directions than the same network without its shortcuts.
review: draft
---

## What it shows

- Samples a section of the loss surface in a two-dimensional plane that contains a trained minimum and points towards other minima found from random starts, and draws the loss on it (Section 3). With filter-wise normalization the picture is the same for networks of different widths (Section 4).
- Reports on CIFAR-10 that a residual network and the same network with its shortcuts removed differ sharply in depth: at 20 layers the two are close, both reaching a test error near 8%, while at 110 layers the network without shortcuts is left at a test error of 16.44% and a training error of 8.73% against 5.79% and 0.042% for the network with them (Section 6, Figure 5, Table 2 of the appendix, whose columns are the initial learning rate, the training loss, the training error and the test error).
- Reports that the contours of the loss surface of the deep network without shortcuts turn chaotic, with large regions where the gradient does not point towards the minimum it was trained to, while those of the residual network keep their shape at 20 and at 110 layers (Section 6).
- Reports that the surfaces of the deep networks with and without shortcuts are drawn for one optimizer, stochastic gradient descent with Nesterov momentum and a weight decay of 0.0005, and that the deeper networks without shortcuts need a smaller initial learning rate of 0.01 (Section 6). The surfaces the paper draws for Adam are of a VGG-9 in Section 7.2, from the principal directions of that optimizer's own trajectory, and are not a comparison with and without shortcuts.
- Reports that the width of the network matters too: a wide residual network has a flatter surface than a narrow one, and the networks with the flattest surfaces have the lowest test errors (Section 6).

## Limits

- The measurement is of one section through one point of parameter space, in a plane chosen by the authors; a section is not the whole surface, and the paper itself cautions that an apparently convex surface only says that the positive curvatures dominate (Section 6, "A note of caution").
- The paper's own framing of what makes a network trainable is a hypothesis it tests on a few architectures: it reads the pictures as supporting the picture of flat minima and easy optimization, and proves nothing. The numbers of Table 2 are for one training run at one learning rate per architecture, and the network without shortcuts is run at 0.01 where the other is run at 0.1.
- Every network here is a convolutional image classifier trained on CIFAR-10 or CIFAR-100; nothing here says what happens on another task.
- The paper does not compare width and depth as two remedies of one difficulty. It reports that increased width prevents chaotic behaviour and that skip connections widen the minimizer, in two separate comparisons (Section 6, Figure 5 against Figure 6).