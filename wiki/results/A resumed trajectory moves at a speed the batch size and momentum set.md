---
type: result
summary: At the end of training the squared norm of the step of a resumed run is the learning rate squared over the batch size times the momentum factor, times the trace of the Hessian, measured on a ResNet-18 resumed on ImageNet.
rigor: empirical
provenance: published
source: "[[kunin2024limiting]]"
locator: "Section 8, Eq. (18) and Figure 7"
assumes: ["[[ImageNet]]", "[[Batch gradient is a centered Gaussian]]", "[[Quadratic loss near a possibly singular minimum]]", "[[SGD with constant momentum and weight decay]]", "[[Stochastic gradient descent (definition)]]"]
unreported: [initialization]
architectures: ["[[Convolutional networks]]"]
about: ["[[SGD noise]]"]
review: draft
---

Resume the training of a pre-trained network with [[Stochastic gradient descent (definition)|stochastic gradient descent]] at a constant learning rate $\eta$, batch size $B$ and momentum parameter $\beta$, and let the loss near the stopping point be quadratic with Hessian $H$ under the Gaussian batch-gradient noise whose covariance is $\sigma^{2} H$. The expected squared norm of the step $\delta_k = \theta_k - \theta_{k-1}$ at stationarity is

$$\mathbb{E}\left[\lVert\delta_k\rVert^{2}\right] = \frac{\eta^2}{B(1-\beta^2)} \, \sigma^{2} \operatorname{tr}(H),$$

so the trajectory of the resumed run moves at a speed set by the learning rate and the batch size through the factor $\eta^2/(B(1-\beta^2))$, and by the curvature of the loss through its trace. On a pre-trained ResNet-18 resumed on ImageNet, varying one hyperparameter at a time from $\eta = 10^{-4}$, $B = 256$, $\beta = 0.9$, the measured $\lVert\delta_k\rVert^{2}$ matches this prediction with $\sigma^{2}\operatorname{tr}(H)$ estimated once from a resumed run of the source's own.

> [!notation]
> - $\delta_k$ — the local displacement at step $k$: the difference between the parameters at two consecutive steps.

```quote
Assuming the limiting dynamics are described by the stationary solution in equation (11),
the expectation of the local displacement is

$$\mathbb{E}_{ss}\left[\|\delta_{t}\|^{2}\right]=\frac{\eta^{2}}{S(1-\beta^{2})}\sigma^{2}\mathrm{tr}\left(H\right),$$

(18)

as derived in appendix G.
[...]
However, we can estimate $\sigma^{2}\mathrm{tr}(H)$ by resuming training for a model, measuring the average $\|\delta_{t}\|^{2}$, and then inverting equation (18).
Using this single estimate, we find that for a sweep of models with varying hyperparameters, equation (18) accurately predicts their instantaneous speed.
Indeed, Fig. 7 shows an exact match between the empirics and theory, which strongly suggests that despite changing hyperparameters at the end of training, the model remains in the same quadratic basin.
```

## Method

The source resumes training of pre-trained ResNet-18 models on ImageNet at the default hyperparameters $\eta = 10^{-4}$, $B = 256$, $\beta = 0.9$, varying each one while keeping the others fixed (Figure 7, top row). The measured quantity is the squared Euclidean norm of the step-to-step displacement $\lVert\delta_k\rVert^{2}$ along the resumed trajectory, averaged over the steps of the run. The prediction is Eq. (18) of the source, derived in Appendix G.1 from the stationary distribution of the Ornstein–Uhlenbeck process in phase space; the source writes the batch size `S` and the momentum `$\beta$`, and here they are $B$ and $\beta$ as everywhere in the wiki. Since the scale $\sigma$ of the gradient noise and the trace of the Hessian are not known separately and the trace is computationally prohibitive for the network, their product is estimated by resuming training of a model, measuring the average squared step and inverting Eq. (18), and held fixed across the sweep.

## Remarks

- The source resumes training of pre-trained ImageNet models, so the data is [[ImageNet]]; the labels of those models are not re-examined, and the source does not report the target. The initialization is the pre-trained checkpoint, which the statement does not fix beyond that.
- The source states the prediction for the stationary distribution of the limiting dynamics and verifies it on finite resumed runs; the match tests the dependence of the speed on $\eta$, $B$ and $\beta$ rather than the constant, which the source estimates from a resumed run of its own, not necessarily one of the sweep.
- The covariance structure $\Sigma = \sigma^2 H$ (Assumption 3 of the source) is derived for a noisy linear teacher; for the network it is assumed, as in the quadratic-loss assumption of [[Quadratic loss near a possibly singular minimum]].
- The same equation reads the local displacement as the width of the minimum. The expected training loss at stationarity under the quadratic approximation is proportional to $\operatorname{tr}(H)$ ([[The expected training loss at the end of SGD is proportional to the ratio of learning rate to batch size times the trace of the Hessian]], a different source under a different setting), and the speed is proportional to it too; the connection between the two is the wiki's, not the source's.
- The empirical part of the source also reports the constant local displacement across five convolutional architectures resumed on ImageNet (Figure 1); the prediction above is checked on the ResNet-18 alone.
