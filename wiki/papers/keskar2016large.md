---
type: paper
title: "On Large-Batch Training for Deep Learning: Generalization Gap and Sharp Minima"
authors: [Nitish Shirish Keskar, Dheevatsa Mudigere, Jorge Nocedal, Mikhail Smelyanskiy, Ping Tak Peter Tang]
year: 2016
venue: "International Conference on Learning Representations (ICLR) 2017"
arxiv: "1609.04836"
doi: 10.48550/arXiv.1609.04836
summary: Reports empirically that large-batch training converges to sharper minima than small-batch training, and proposes a neighbourhood sharpness metric to measure the sensitivity of a solution.
review: draft
---

## What it shows

- Large-batch training reaches a similar training-loss value as small-batch training but generalizes worse, and the paper reports that the generalization gap is correlated with the large-batch solution being sharper.
- Sharpness of a minimizer is characterized by the magnitude of the eigenvalues of the Hessian, but their computation is prohibitive in deep learning applications, so the paper proposes a computationally feasible sensitivity measure.
- The metric is the largest increase of the training loss over a bounded neighbourhood of the solution, normalised by one plus the training loss at the solution and scaled by a hundred ([[Neighborhood loss sharpness (definition)]]).
- On fully connected, shallow convolutional and deep convolutional networks on MNIST, TIMIT and CIFAR-10, the large-batch solutions are one to two orders of magnitude sharper than the small-batch ones, in both full space and a random subspace.
- The paper reads this as evidence that, it appears, noise in the gradient pushes the iterates out of the basin of attraction of sharp minimizers and encourages movement towards a flatter minimizer where noise will not cause exit from that basin.

## Limits

- The claim that sharp minima generalize poorly is supported by numerical evidence on the architectures and datasets studied, not by a theorem; the paper presents its explanation as numerical evidence for a view others have conjectured, not as a theorem.
- The paper's own sharpness metric is a neighbourhood quantity, not the largest Hessian eigenvalue, and the two do not have to rank minima alike.
- The observation that large-batch solutions are sharper does not by itself say that flattening the solution would improve generalization; [[dinh2017sharp]] show that the sharpness of a minimum can be changed by reparametrization without changing the function it computes.