---
type: paper
title: "Deep Information Propagation"
authors: [Samuel S. Schoenholz, Justin Gilmer, Surya Ganguli, Jascha Sohl-Dickstein]
year: 2017
venue: International Conference on Learning Representations (ICLR) 2017
arxiv: "1611.01232"
summary: Derives depth scales for signal and gradient propagation in wide random networks, links the correlation depth scale to the order-to-chaos transition, and bounds the trainable depth.
review: draft
---

## What it shows

- For a fully connected network with independent Gaussian weights of variance `sigma_w^2 / N_l` and Gaussian biases of variance `sigma_b^2`, taken in the mean-field approximation at large width, the variance of one input and the correlation of two inputs obey the recursions of Section 2, Eqs. (3) and (4).
- The correlation fixed point `c^* = 1` is stable when the stretch factor `chi_1` of Eq. (5) is below one and unstable when it is above; `chi_1 = 1` is the critical line between an ordered phase, in which inputs become asymptotically correlated, and a chaotic phase, in which they become decorrelated (Section 2).
- The approach of the variance and the correlation to their fixed points is exponential in depth over the depth scales `xi_q` and `xi_c` of Eqs. (7) and (9); the correlation depth scale `xi_c` diverges at the order-to-chaos transition (Section 3).
- Dropout on the activations removes the fixed point `c^* = 1` for every positive weight variance and every dropout rate below one, so the critical point and the divergence of `xi_c` disappear (Section 3.1, Eqs. (12) and (13)).
- A mean-field recursion for backpropagated gradients gives the depth scale `xi_nabla` of Eq. (16), whose reciprocal is `-log chi_1`; gradients vanish over that scale in the ordered phase and explode over it in the chaotic phase (Section 4).
- Trains networks of depth 10 to 300 on MNIST and CIFAR-10 with SGD and RMSProp and reports that they are trainable when the depth is not much larger than `6 xi_c` (Section 5, Figure 5).

## Limits

- The analysis is a mean-field approximation: the pre-activations are replaced by Gaussians with matching first two moments, and the weight matrices used in backpropagation are treated as independent of those used in the forward pass (Sections 2 and 4).
- The paper states that the framework does not apply to unbounded activations such as rectified linear units, for which there are phases in which the variance recursion has no fixed point, and that it applies directly only to fully connected feed-forward networks (Section 6).
- The statement that a network is trainable when its depth is not much larger than `6 xi_c` is a hypothesis tested by training runs, not a theorem; the runs are on MNIST and CIFAR-10, with the learning rates and step counts of Section 5.
- The depth scales are asymptotic statements about large depth; the paper measures them by fitting exponentials to the recursions and to finite networks (Section 3 and Figures 2 to 4).
