---
type: open-problem
summary: "For a finite residual network, how far above the initial stability threshold can the step size rise before training diverges?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> For a finite residual network trained with a constant step size, what is the largest step size above the initial stability threshold $2/\lambda_{\max}(H_0)$ at which training still recovers from the early instability and reaches a low-loss solution, and how does that excess depend on the network's depth, width and residual connections?

## The question

Let a residual network of finite depth and width be initialized with parameters $\theta_0$, let $H_0 = \nabla_\theta^2 \mathcal{L}(\theta_0)$ be the Hessian of the training objective at initialization, and let $\eta_0 = 2/\lambda_{\max}(H_0)$ be the initial stability threshold of gradient descent, the value above which a quadratic objective diverges along its top eigendirection ([[Gradient descent diverges on a quadratic above the stability threshold]]). The question asks for the largest step size $\eta_{\mathrm{rec}}$ such that, with every other part of the training setup fixed, training at step size $\eta_{\mathrm{rec}}$ does not diverge and reaches a low-loss solution, and for the ratio $\eta_{\mathrm{rec}}/\eta_0$ as a function of the residual architecture and its depth and width.

No source that this page cites states this question as a theorem or a named conjecture. For a precise statement one would have to fix: the residual family (for example a deep residual network with specified block, skip path and normalization), the loss and target distribution, the initialization, whether the optimizer is full-batch gradient descent or mini-batch SGD and its batch size and momentum, the criterion for recovery versus divergence, and the time horizon over which that criterion is evaluated. Different sources call different quantities the maximum learning rate: a threshold defined by validation accuracy within a fixed number of epochs, a threshold above which the training loss diverges, and a threshold for the catapult phase. They also measure the threshold against different curvature quantities, the initial Hessian eigenvalue or the tangent-kernel norm.

## What is known

The exact results are for solvable models, while the evidence for finite networks is empirical.

On a quadratic objective, the threshold is exact and every step above it diverges:

![[Gradient descent diverges on a quadratic above the stability threshold]]

The neural quadratic model of a two-layer ReLU network and the one-hidden-layer linear network give a solvable maximum above the stability threshold:

![[The neural quadratic model shows the catapult on one training example]]

![[The curvature of the one-sample linear network falls during the catapult phase]]

These models put the maximum at twice the initial stability threshold, not at an architecture-dependent larger multiple. Deep linear networks have a necessary step-size bound from Lyapunov stability and an identity-initialization convergence bound obtained by diagonalizing the dynamics and applying a scalar convergence lemma, but those bounds are not written relative to the initial Hessian threshold:

![[The step size for convergence of a deep linear network is bounded by depth and target singular value]]

![[Identity initialization allows the largest step size in deep linear networks]]

For finite fully connected ReLU networks, the source of [[iyer2023maximal]] reports that the maximum initial step size can exceed the initial Hessian threshold and proves a bound on the expected initial sharpness:

![[The maximal initial learning rate exceeds two over the initial sharpness]]

![[The expected initial sharpness of a ReLU network scales with depth times width]]

The finite residual-network evidence comes from experiments with catapult dynamics and the maximum learning rate:

![[Deep networks trained with SGD show the catapult effect]]

![[There is a maximum learning rate above which gradient descent diverges]]

![[The catapult occurs in the top eigenspace of the tangent kernel]]

Together these results say that for the residual networks tested, training is reported to recover at step sizes above the initial stability threshold and to persist up to a maximum of roughly twelve over the initial tangent-kernel curvature in [[lewkowycz2020large]], equivalently roughly six times the critical learning rate when the critical rate is two over the curvature. The source treats that value as the maximum learning rate and conjectures it is typical of ReLU networks, while [[zhu2024catapults]] states the general divergence threshold as a remark.

## What a solution would have to show

A proof would have to give two-sided bounds on $\eta_{\mathrm{rec}}/\eta_0$ for a named finite residual architecture, loss, initialization and optimizer, with an explicit dependence on depth, width and the scale of the residual branch, and would have to show that trajectories at step sizes in that range both avoid divergence and converge to a low-loss solution. An experiment would have to measure the ratio systematically across residual architectures and depths and compare it with the same measurement for the corresponding non-residual network, using the same loss, initialization, batch size and stopping rule, and it would have to distinguish a genuine maximum recoverable step size from a validation-accuracy threshold or from the edge-of-stability plateau.

The exact results above do not concern a finite nonlinear residual network: [[The neural quadratic model shows the catapult on one training example]] is for the neural quadratic model of a two-layer network, [[The curvature of the one-sample linear network falls during the catapult phase]] for a one-hidden-layer linear network, and [[The step size for convergence of a deep linear network is bounded by depth and target singular value]] and [[Identity initialization allows the largest step size in deep linear networks]] for deep linear networks. The deep-linear bounds are not expressed against the initial Hessian threshold; the bound of Corollary 1 is necessary for convergence to a global optimum, while the bound of Theorem 2 is a sufficient condition for convergence under identity initialization. The fully connected empirical finding [[The maximal initial learning rate exceeds two over the initial sharpness]] uses a validation-accuracy criterion and does not address residual connections; the sharpness bound [[The expected initial sharpness of a ReLU network scales with depth times width]] concerns the Hessian at initialization and does not concern step sizes.

## Approaches tried

- **Solvable models and phase diagrams.** [[zhu2024quadratic]] and [[lewkowycz2020large]] analyze the neural quadratic model and the one-hidden-layer linear network, where the update equations reduce to a small dynamical system and the maximum learning rate can be located. These give the baseline constant of twice the threshold for those models and identify the catapult mechanism, but stop before finite nonlinear networks.
- **Lyapunov stability of deep linear networks.** [[nar2018step]] treats gradient descent as a discrete-time dynamical system and derives necessary step-size bounds for deep linear networks and two-layer ReLU networks, and shows that identity initialization, equivalent to zero initialization of a linear residual network, gives the almost-tight step size for symmetric positive semidefinite targets. The source notes that identity initialization of a deep linear network is equivalent to zero initialization of a linear residual network, and offers Theorem 2 as an explanation for the performance of deep residual networks.
- **Empirical catapult experiments.** [[lewkowycz2020large]] reports catapult phases and a maximum learning rate about twelve over the initial tangent-kernel curvature for fully connected, convolutional and Wide ResNet networks trained by SGD, and conjectures this is typical of ReLU networks; [[zhu2024catapults]] reports the maximum at about six times the critical rate for ReLU networks, including Wide ResNets, and locates the catapult in the top eigenspace of the tangent kernel. In [[lewkowycz2020large]] the experiments train fully connected, convolutional and Wide ResNet networks by SGD on MNIST and CIFAR; in [[zhu2024catapults]] the experiments train five-layer fully connected and convolutional networks and Wide ResNets 10-10 by gradient descent on CIFAR-10, SVHN and a synthetic dataset, and its Remark 1 attributes the ReLU value of six times the critical rate to [[lewkowycz2020large]] while its experiments illustrate the catapult in the top eigenspace.
- **Maximal initial learning rate and initial sharpness.** [[iyer2023maximal]] defines a different maximum, the largest constant learning rate reaching a validation-accuracy threshold within ten epochs, and reports that it exceeds the initial Hessian threshold in finite fully connected ReLU networks, together with a proved bound on the expected initial sharpness. Its appendix reports only a preliminary ResNet-20 experiment without a bound, and the paper lists non-fully-connected and residual layers as future work.
