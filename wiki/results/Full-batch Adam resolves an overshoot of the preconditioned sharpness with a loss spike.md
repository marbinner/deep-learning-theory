---
type: result
summary: In full-batch Adam on a fully connected network on CIFAR-10, an overshoot of the preconditioned sharpness shows as a loss spike and is resolved by the rise of the second moment, which lowers it below the threshold again.
rigor: empirical
provenance: published
source: "[[cohen2022adaptive]]"
locator: "Section 6, Figure 9"
assumes: ["[[Adam]]", "[[CIFAR-10]]", "[[Full-batch training]]", "[[Weight variance one over the fan-in]]"]
unreported: ["objective"]
shows: ["[[Loss spike]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

A fully connected network is trained on [[CIFAR-10]] by full-batch [[Adam]] with $\beta_1 = 0.9$ and $\beta_2 = 0.99$, and the [[Sharpness (definition)|sharpness]] $\lambda_{\max}(H_t)$ and the preconditioned sharpness $\lambda_{\max}(P_t^{-1} H_t)$ are measured during training, where $H_t$ is the Hessian of the training loss at the iterate and $P_t$ is the optimizer's preconditioner. The source reports the following cycle:

- While the preconditioned sharpness is below the stability threshold of the optimizer, which is $38/\eta$ for $\beta_1 = 0.9$, both the sharpness and the preconditioned sharpness rise.
- When the preconditioned sharpness crosses the threshold, Adam oscillates explosively along the top eigenvector of the preconditioned Hessian, and the training loss spikes.
- The large gradients of that oscillation raise the second-moment accumulator $\nu_t$, and with it the preconditioner $P_t$, which lowers the preconditioned sharpness below the threshold again; the large gradients then stop and the cycle repeats.
- At a larger learning rate the overshoot is resolved differently: both the sharpness and the preconditioned sharpness fall, as in the catapult of non-adaptive optimizers.
- The raw sharpness keeps rising throughout, so the adaptive optimizer reaches regions of higher curvature than a non-adaptive one at its threshold, which is the adaptive edge of stability.

```quote
In the top row, which corresponds to the small learning rate, we observe the following cycle. Whenever the preconditioned sharpness is below the stability threshold, both the sharpness and preconditioned sharpness rise. Eventually, the preconditioned sharpness crosses the stability threshold — an event which we mark with a vertical dotted red line. This causes Adam to oscillate explosively along a certain direction, as discussed in §2 (see Appendix E for more evidence). The large gradients associated with this explosive growth increase the second-moment accumulator $\boldsymbol{\nu}_{t}$ and hence Adam’s preconditioner $\mathbf{P}_{t}$. This increase in $\mathbf{P}_{t}$ in turn causes the preconditioned sharpness $\lambda_{1}(\mathbf{P}_{t}^{-1}\mathbf{H}_{t})$ to decrease until it drops below the stability threshold, at which point the large gradients go away. The cycle then repeats itself.
```

> [!notation]
> - $P_t$ — the preconditioner of the adaptive optimizer at step $t$: the diagonal matrix by which the gradient is divided in each coordinate.

## Method

The network is a fully connected network trained on the full CIFAR-10 training set with full-batch Adam without bias correction, at four learning rates between $5 \times 10^{-5}$ and $4 \times 10^{-4}$ with $\beta_1 = 0.9$ and $\beta_2 = 0.99$. The paper zooms into 200 steps of training at two learning rates and plots the training loss, the top four eigenvalues of the preconditioned Hessian, the squared norm of the semi-preconditioned gradient, its part along the top four eigenvectors, and the remainder. The sharpness is the largest eigenvalue of the Hessian of the training loss, computed by the paper's Hessian-eigenvalue routine.

## Remarks

- The statement is about full-batch Adam. The paper reports similar equilibration in the minibatch setting, but weaker: the preconditioned sharpness stays below the full-batch threshold, and it is smaller at smaller batch sizes and at larger learning rates.
- The paper does not give a closed model of the height or the period of the spike. It reports the cycle in a zoom of 200 steps and connects the two ways of resolving an overshoot to the learning rate.
- The source's $\beta_2$ is the decay of the second moment of [[Adam]]; a small $\beta_2$ makes the preconditioner adapt faster, and the paper reports that Adam then finds sharper solutions.
- The threshold $38/\eta$ is the stability threshold of preconditioned heavy-ball momentum with an exponential moving average, derived in the paper's appendix for a quadratic; the equilibration at that value is an empirical finding.
