---
type: definition
kind: procedure
family: optimizer
summary: Stochastic gradient descent with momentum whose per-layer learning rate is set by a trust coefficient times the layer's weight norm over its gradient norm, for large-batch training of convolutional networks.
axis: algorithm
source: "[[you2017large]]"
locator: "Section 4, Equations (4)-(6) and Algorithm 1"
order: first
adaptive: no
momentum: heavy-ball
decoupled-weight-decay: no
state-per-parameter: 1
update-geometry: preconditioned
review: draft
---

**LARS** (layer-wise adaptive rate scaling) is [[Stochastic gradient descent (definition)|stochastic gradient descent]] with heavy-ball momentum in which every layer $l$ takes its step at its own learning rate, set so that the length of the layer's update is controlled by the size of its weights. Write $W^{(l)}_t$ for the weights of layer $l$ at step $t$, $g^{(l)}_t$ for the stochastic gradient of the loss on them, and $\eta_t$ for the global learning rate, which in the source's Algorithm 1 decays as $\eta_t = \eta_0 (1 - t/T)^2$ over $T$ steps. The update of the layer is

$$W^{(l)}_{t+1} = W^{(l)}_t - \eta_{t+1} \, \alpha_{\mathrm{local}}^{(l,t)} \, \bigl( g^{(l)}_t + \rho_{\mathrm{decay}} \, W^{(l)}_t \bigr),$$

where $\rho_{\mathrm{decay}}$ is the weight-decay coefficient that enters the gradient step as a penalty, and $\alpha_{\mathrm{local}}^{(l,t)}$ is the local learning rate of layer $l$,

$$\alpha_{\mathrm{local}}^{(l,t)} = \tau \, \frac{\lVert W^{(l)}_t \rVert}{\lVert g^{(l)}_t \rVert + \rho_{\mathrm{decay}} \, \lVert W^{(l)}_t \rVert},$$

with $\tau$ the trust coefficient: it says how much of the layer's weight norm the layer may change in one update. Without the decay term the local rate is $\alpha_{\mathrm{local}}^{(l,t)} = \tau \, \lVert W^{(l)}_t \rVert / \lVert g^{(l)}_t \rVert$, and the magnitude of the step of each layer then does not depend on the magnitude of its gradient. The direction of the step is the Euclidean one of [[Stochastic gradient descent (definition)|stochastic gradient descent]] with heavy-ball momentum; the scale of each layer is set by the local rate, which the source considers a block-diagonal re-scaling of the step.

```quote
We would like to use different approach. We use local LR $\lambda^{l}$ for each layer $l$: [...] where $\gamma$ is a global LR. Local LR $\lambda^{l}$ is defined for each layer through "trust" coefficient $\eta<1$: [...] The $\eta$ defines how much we trust the layer to change its weights during one update
```

> [!notation]
> - $\alpha_{\mathrm{local}}^{(l,t)}$ — the local learning rate of layer $l$ at step $t$: the trust coefficient times the ratio of the norm of the layer's weights to the norm of its gradient, with the weight-decay term in the denominator.
> - $\tau$ — the trust coefficient: how much of a layer's weight norm the layer changes in one update.
> - $\rho_{\mathrm{decay}}$ — the weight-decay coefficient: it enters the gradient of each layer as a penalty on that layer's weights.
> - $T$ — the number of training steps.
> - $\eta_0$ — the global learning rate at the first step.
> - $u_{\mathrm{vel}}$ — the velocity of the heavy-ball iteration in the Remarks, written $u_{\mathrm{vel}}(t)$ at step $t$: the accumulated step, with the learning rate multiplied into it at every step.

## Remarks

- The source writes the weights of layer $l$ as `w^l`, the local learning rate as `\lambda^{l}`, the global learning rate as `\gamma`, the trust coefficient as `\eta` and the weight-decay coefficient as `\beta`; this note writes $\eta_t$ for the global rate, $\alpha_{\mathrm{local}}^{(l,t)}$ for the local rate, $\tau$ for the trust coefficient and $\rho_{\mathrm{decay}}$ for the decay coefficient, since the wiki keeps $\eta$ for the learning rate, $\lambda$ for the strength of a penalty, and the bare symbols `\alpha`, `\rho` and `u` for other quantities on the pages this note is read from.
- The momentum update is the heavy-ball form in which the learning rate is multiplied into the velocity before it is accumulated: $u_{\mathrm{vel}}(t+1) = m \, u_{\mathrm{vel}}(t) + \eta_{t+1} \alpha_{\mathrm{local}}^{(l,t)} (g_t + \rho_{\mathrm{decay}} W_t)$, with $u_{\mathrm{vel}}(0) = 0$ and $W_{t+1} = W_t - u_{\mathrm{vel}}(t+1)$, where $m$ is the momentum coefficient the source writes as `m` and reports as 0.9 for its runs (Section 5).
- The source considers LARS a private case of the block-diagonal re-scaling of Lafond et al. (2017), and says the per-layer local rate does not depend on the magnitude of the gradient, which helps partially eliminate the vanishing and exploding gradient problems (Section 4).
- The source states two differences from adaptive algorithms such as Adam and RMSProp: LARS uses a separate learning rate for each layer and not for each weight, which it says leads to better stability, and the magnitude of the update is controlled with respect to the weight norm (Section 1).
- The trust coefficient the source reports is $\eta = 0.001$ for the Alexnet and Alexnet-BN runs (Section 5) and is not stated for the ResNet-50 runs (Table 4 and its note).
