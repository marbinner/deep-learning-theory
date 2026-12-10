---
type: paper
title: "Delving Deep into Rectifiers: Surpassing Human-Level Performance on ImageNet Classification"
authors: [Kaiming He, Xiangyu Zhang, Shaoqing Ren, Jian Sun]
year: 2015
venue: "Proceedings of the IEEE International Conference on Computer Vision (ICCV) 2015, pp. 1026-1034"
arxiv: "1502.01852"
summary: Derives an initialization for rectifier networks whose weight variance is twice the inverse of the fan-in, and reports that it lets a 30-layer network train where the Xavier initialization stalls.
review: draft
---

## What it shows

- With a rectifier, the activation of a unit is zero on half of its inputs, so the expected square of the activation is half the variance of the preactivation; the variance of the preactivation of a layer is then the number of connections of a unit times the weight variance times the variance of the layer below, up to the factor one half that the rectifier contributes (Section 2.2, Eqs. (6)-(8)).
- Requiring the product of the per-layer factors over `L` layers to be one gives `(1/2) n_l Var(w_l) = 1`, that is a zero-mean Gaussian with standard deviation `sqrt(2/n_l)`, where `n_l = k^2 c` is the number of connections of a response; the backward pass gives the same condition with `n̂_l = k^2 d`, the number of connections of a filter (Section 2.2, Eqs. (9)-(14)).
- Either of the two conditions suffices for both signals, because the ratio of the forward and backward products is a ratio of channel counts that is not small in the designs the paper uses (Section 2.2).
- For a parametric rectified linear unit with initialized coefficient `a` the condition becomes `(1/2)(1 + a^2) n_l Var(w_l) = 1`, which is the rectifier for `a = 0` and the linear case of Xavier for `a = 1` (Section 2.2, Eq. (15)).
- On a 30-layer rectified convolutional network trained on ImageNet, the initialization makes the model converge while the Xavier initialization stalls with diminishing gradients; at 22 layers both converge, and the new one reduces the error earlier (Section 2.2, Figures 2 and 3).
- The 30-layer model reaches 38.56/16.59 top-1/top-5 error, worse than the 14-layer model of the paper, so the deeper model that the initialization makes trainable does not improve accuracy (Section 2.2).

## Limits

The derivation is a variance argument under the assumptions that the weights are independent with zero mean and a symmetric distribution, that the biases are zero, that the activations of a layer are independent of each other and of the weights, and that the derivative of the rectifier is independent of the back-propagated gradient; it is not a theorem. The paper reports that its experiments on ImageNet did not benefit from the extremely deep models that the initialization makes trainable, and the comparison of the two initializations is a comparison of training curves on one architecture family and one dataset.
