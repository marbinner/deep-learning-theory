---
type: paper
title: "Adaptive Gradient Methods at the Edge of Stability"
authors: [Jeremy M. Cohen, Behrooz Ghorbani, Shankar Krishnan, Naman Agarwal, Sourabh Medapati, Michal Badura, Daniel Suo, David Cardoze, Zachary Nado, George E. Dahl, Justin Gilmer]
year: 2022
venue: "arXiv preprint"
arxiv: "2207.14484"
summary: Shows empirically that full-batch adaptive optimizers keep the preconditioned sharpness at their own stability threshold, and that Adam resolves each overshoot by a burst of large gradients that raises its second moment.
review: draft
---

## What it shows

- In full-batch training with Adam, the largest eigenvalue of the preconditioned Hessian equilibrates at the stability threshold of preconditioned heavy-ball momentum with an exponential moving average, which is $38/\eta$ for a first-moment decay of 0.9. The paper calls this the adaptive edge of stability and reports it for a fully connected network on CIFAR-10, a convolutional network, an un-normalized Wide ResNet on CIFAR-10 and a batch-normalized Wide ResNet on CIFAR-100.
- The same equilibration is reported for eight adaptive optimizers, including AdamW, Adafactor, AMSGrad, Padam, [[NAdam]], RMSProp and AdaGrad, and in the minibatch setting for a ResNet-50 on ImageNet and for pre- and post-layer-normalization transformers on WMT translation.
- Unlike non-adaptive optimizers at the edge of stability, Adam keeps advancing into regions of higher raw sharpness, because it can lower the preconditioned sharpness by raising the preconditioner instead of by lowering the Hessian.
- The paper describes the cycle that produces the loss spikes of full-batch Adam: when the preconditioned sharpness crosses the threshold the iterates oscillate explosively along the top eigenvector, the large gradients raise the second-moment accumulator, the preconditioner rises, the preconditioned sharpness falls back below the threshold, and the cycle repeats.
- The resolution of an overshoot depends on the learning rate: at a small learning rate the preconditioner rises and the raw sharpness keeps growing, while at a large learning rate both the sharpness and the preconditioned sharpness fall, as in the catapult of non-adaptive optimizers.
- Adam finds sharper solutions when the learning rate or the second-moment decay is small, and at a comparable training speed it finds a sharper solution than momentum gradient descent.

## Limits

- The equilibration at the threshold is empirical; the paper proves only the linear stability thresholds of preconditioned momentum on a quadratic, in its appendix.
- The full-batch results are for full-batch adaptive optimizers (Adam and seven others); the minibatch results are reported as similar but weaker, with the preconditioned sharpness below the full-batch threshold and smaller at smaller batch sizes.
- The cycle is described for full-batch Adam and illustrated by zooming into 200 steps of training; the paper does not give a closed model of the spike height or of its period.
- The paper does not claim a causal relation between the sharpness at the solution and generalization; it reports only that the lower sharpness found at a higher learning rate or a larger second-moment decay coincides with better test error.
