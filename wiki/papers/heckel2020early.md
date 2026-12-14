---
type: paper
title: "Early Stopping in Deep Networks: Double Descent and How to Eliminate it"
authors: [Reinhard Heckel, Fatih Furkan Yilmaz]
year: 2021
venue: International Conference on Learning Representations (ICLR 2021)
arxiv: "2007.10099"
summary: Shows that epoch-wise double descent arises from a superposition of bias-variance tradeoffs across the layers of a network, not from training time controlling the model complexity, and that scaling the stepsizes of the layers eliminates it.
review: draft
---

## What it shows

- That [[double descent]] as a function of training epochs, observed by [[nakkiran2021deep]] and conjectured by them to arise because training time controls the "effective model complexity", arises for a different reason: a superposition of two or more bias-variance tradeoffs that arise because different parts of the network are learned at different epochs (Sections 1 and 1.1).
- For early-stopped least squares on a Gaussian linear model with differently scaled features, the risk as a function of the stopping time is a superposition of U-shaped bias-variance tradeoffs, and a double descent shaped risk curve arises when the tradeoffs have minima at different iterations (Theorem 1, Section 2).
- For a two-layer ReLU network trained by early stopped gradient descent on a quadratic loss, the test error is bounded by a superposition of bias-variance tradeoffs governed by the initialization scales and stepsizes of the two layers (Theorem 2, Section 3).
- For the linear model, epoch-wise double descent is eliminated by scaling the stepsizes of the features so that the individual bias-variance tradeoffs overlap (Proposition 1, Section 2); for the two-layer network the source shows numerically that a smaller stepsize for the second layer removes the peak (Section 3.1).
- On [[CIFAR-10]] with 20% random label noise, a five-layer convolutional network and a ResNet-18 show epoch-wise double descent, and scaling the stepsizes of the fully connected layer (CNN) or of the later half of the layers (ResNet-18) eliminates or mitigates it (Section 4).

## Limits

- The theory covers linear regression and a two-layer network under a general joint distribution of unit-norm inputs and bounded labels; the linear-model data appears only in the numerical illustration of Theorem 2; the convolutional networks are studied empirically (Sections 2 to 4).
- The paper does not test the [[Effective model complexity]] account of epoch-wise double descent directly; it argues that the account does not explain the observed curve, since the overall variance is increasing as a function of training epochs, as opposed to being unimodal (Section 1.2, Appendix B).
- The same two authors have a companion paper on the same phenomenon read through the regularization strength rather than the training time: Yilmaz and Heckel, "Regularization-wise double descent: Why it occurs and how to eliminate it", ISIT 2022, 426-431, DOI 10.1109/ISIT50566.2022.9834569 (arXiv:2206.01378). Its theorems are about the risk as a function of the ridge penalty, not of the stopping time, and it never names the conjecture this paper argues against; it is a different paper and not a published version of this one, and it is not cited here.
