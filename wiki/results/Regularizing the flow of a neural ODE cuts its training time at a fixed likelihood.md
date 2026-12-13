---
type: result
summary: A continuous normalizing flow trained with kinetic-energy and Jacobian regularization reaches the same validation log-likelihood as unregularized FFJORD at a fraction of the wall-clock training time, on the two datasets the source compares.
rigor: empirical
provenance: published
source: "[[finlay2020train]]"
locator: "Table 1 and Figure 3"
assumes: ["[[ODE network]]", "[[MNIST]]", "[[CIFAR-10]]", "[[The regularized flow is trained by maximum likelihood with the kinetic-energy and Jacobian penalties added]]", "[[The flow is initialized so that its velocity field vanishes and training begins at the identity map]]", "[[A fixed-grid four-stage Runge-Kutta solver of step size 0.25 during training]]", "[[Adam]]"]
unreported: [regime]
uses: ["[[Adjoint sensitivity method]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Neural ODEs]]"]
review: draft
---

A continuous normalizing flow trained by maximum likelihood through an adaptive ODE solver can take prohibitively long to train, because the solver refines its step size wherever the learned dynamics are irregular. On [[MNIST]] and CIFAR10 — the two datasets the source trains both models on — adding the kinetic-energy penalty $\kappa_{\mathrm{K}} \int_{0}^{T\,} \lVert v \rVert^2 \mathrm{d}\tau$ and the Jacobian penalty $\kappa_{\mathrm{J}} \int_{0}^{T\,} \lVert J \rVert_{\mathrm{F}}^2 \mathrm{d}\tau$ to the flow's objective brings the training time down at a fixed log-likelihood: the source's own run of unregularized FFJORD reaches 0.97 bits/dim on MNIST in 68.5 hours and 3.36 bits/dim on CIFAR10 in 91.3 hours, while the regularized flow reaches 0.97 and 3.38 bits/dim in 24.4 and 31.8 hours; on the two larger datasets the source trains the regularized flow alone, with no unregularized comparison. During training the number of function evaluations the adaptive solver takes correlates strongly with the Frobenius norm of the vector field's Jacobian, which the two penalties hold down.

> [!notation]
> - $v$ — the velocity field of the flow, as [[finlay2020train]] writes it; the source writes it `f`.
> - $T$ — the final time of the flow, as the source writes it.
> - $\kappa_{\mathrm{K}}$ — the strength of the kinetic-energy regularization; the source writes it `lambda_K`.
> - $\kappa_{\mathrm{J}}$ — the strength of the Jacobian regularization; the source writes it `lambda_J`.
> - $\tau$ — the running time inside the integrals of the two penalties; the source writes it `s`.
> - $\zeta_\tau$ — the state of the flow at time $\tau$; the source writes it `z`, with `t` the time.
> - $J$ — the Jacobian $\partial v / \partial \zeta$ of the velocity field with respect to the state; the source writes it `grad f`.
> - $\mathrm{F}$ — the subscript that marks the Frobenius norm of a matrix.

```quote
Training neural ODEs on large datasets has not been tractable due to the necessity of allowing the adaptive numerical ODE solver to refine its step size to very small values. [...] Our method (FFJORD with RNODE) has comparable log-likelihood as FFJORD but is significantly faster. [...] The correlation is remarkably strong: dynamics governed by a poorly conditioned Jacobian matrix require the adaptive solver to take many small time steps. [...] In summary, our proposed regularized neural ODE (RNODE) achieves the same performance as the baseline, while reducing the wall-clock training time by many hours or even days.
```

## Method

The source trains FFJORD continuous normalizing flows on the four datasets — MNIST, CIFAR10, downsampled ImageNet64 and CelebA-HQ256 — with an identical architecture, a piecewise-constant-in-time vector field of four-layer convolutional networks with softplus activations (Section 6), and compares its own run of unregularized FFJORD ("vanilla") with the same architecture trained with the two regularization terms added to the objective (Eq. (17)); the comparison of training times is on MNIST and CIFAR10, the two datasets on which the source trains both models, the reference run solved with adaptive Runge-Kutta 4(5) at tolerance $10^{-5}$ and the regularized run on these two datasets with a fixed-grid four-stage Runge-Kutta solver of step size $0.25$ (the adaptive solver on the two larger datasets), both trained with Adam; the log-likelihoods are measured in bits/dim on the validation images with uniform dequantization, and the times are wall-clock hours on the source's hardware (Sections 5 and 6, Table 1). The correlation between the number of function evaluations and the Jacobian norm is measured during training of vanilla FFJORD on CIFAR10 with an adaptive solver (Figure 3); the ablation of the two regularizers separately, with a fixed-step solver, is in Figure 5.

## Remarks

- The finding is what the source reports for these two datasets, this architecture and this hardware; the comparison with the original FFJORD paper's numbers is in the source's Table 1 and differs from its own run.
- No theorem behind it is claimed: the Benamou–Brenier correspondence makes the kinetic-energy penalty the optimal-transport objective at the population level, but the gain on a fitted model is an empirical measurement.
- With the regularization, a fixed-grid four-stage Runge-Kutta solver with step size $0.25$ suffices during training on MNIST and CIFAR10, where the reference implementation needs the adaptive solver and less accurate solvers give numerically unstable training (Section 6).
- The Jacobian penalty is an unbiased Monte-Carlo estimate that reuses the computation the divergence estimate already needs, so it costs essentially nothing per step (Section 4); the kinetic-energy term needs only a dot product (Section 5).