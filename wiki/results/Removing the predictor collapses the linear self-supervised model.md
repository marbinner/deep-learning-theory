---
type: result
kind: theorem
summary: In the linear self-supervised model with the predictor fixed at the identity and a positive weight decay rate, the online weights decay exponentially to zero.
rigor: proved
provenance: published
source: "[[tian2021dynamics]]"
locator: "The remark after Theorem 2, Appendix A"
assumes: ["[[Linear self-supervised model with a predictor]]", "[[Stop-gradient prediction loss]]", "[[Gradient flow (definition)]]"]
independent-of: ["data", "initialization", "regime"]
shows: ["[[Representational collapse]]"]
about: ["[[Non-contrastive self-supervised learning]]"]
review: draft
---

In the [[Linear self-supervised model with a predictor]], set the predictor to the identity, $P = I_m$, and keep the stop-gradient of the [[Stop-gradient prediction loss]]. Then [[Gradient flow (definition)|gradient flow]] of the loss reduces to

$$\frac{\mathrm{d}}{\mathrm{d}t} W^{(1)} = -(\Sigma_{\mathrm{aug}} + \lambda I_d)\, W^{(1)} ,$$

and the matrix $\Sigma_{\mathrm{aug}} + \lambda I_d$ is positive definite when the weight decay rate $\lambda$ is positive, because $\Sigma_{\mathrm{aug}}$ is a covariance and $\lambda I_d$ is positive definite. The solution is $W^{(1)}(t) = \exp(-(\Sigma_{\mathrm{aug}} + \lambda I_d)t)\, W^{(1)}(0)$, which tends to zero as $t \to \infty$: the representation [[Representational collapse|collapses]].

```quote
Remark. Note that if $W_{a}=W$ and we choose not to use the predictor ($W_{p}=I$), then no matter whether we choose to use stop-gradient or not, $W(t)$ always goes to $0$. The theorem above already proved that without stop gradient, it is the case. When there is stop gradient, from Eqn. 3, we have:

$$\dot{W}=-(X^{\prime}+\eta I)W$$

(57)

Note that $X^{\prime}+\eta I$ is a PD matrix and with similar arguments, $W(t)\rightarrow 0$.
```

## Proof

The source derives it in Appendix A, in the unnumbered remark after the proof of Theorem 2, from its Eqn. 3 for the online network with $P = I$ and the target equal to the online weights. Each column of $W^{(1)}$ then follows $\dot w = -(\Sigma_{\mathrm{aug}} + \lambda I_d)w$, and a positive-definite matrix has a positive smallest eigenvalue, so every column decays exponentially.

## Remarks

- The source writes the augmentation covariance as `X^{\prime}`, the online weights as `W` and the weight decay rate as `\eta`; this wiki writes $\Sigma_{\mathrm{aug}}$, $W^{(1)}$ and $\lambda$.
- The source states the result for both cases, with and without the stop-gradient: without it, [[Removing the stop-gradient collapses the linear self-supervised model]] applies, and with it the dynamics is the linear flow above. The predictor is what changes the dynamics; without it the collapsed fixed point is the only one when the eigenvalues of $\Sigma_{\mathrm{data}}\Sigma_{\mathrm{aug}}^{-1}$ are generically below 1, as they are for additive scrambling (Appendix D.3 of the source); for multiplicative scrambling non-collapsed fixed points can exist when an eigenvector of the data covariance lies in the preserved subspace.
- The source adds that the predictor therefore matters although it adds no expressive power to the online network: it does not change the set of functions the online network can compute, only whether the weights that compute them survive training (Appendix D.3 of the source).
- The decay is to the zero matrix, not merely to a low-rank one: setting the predictor to the identity is not the same as [[Dimensional collapse]], where the representation keeps a lower-dimensional subspace.
