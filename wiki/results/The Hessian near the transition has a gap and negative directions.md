---
type: result
summary: Near the transition the Hessian of a fully connected network splits into a gapped part with a delta peak at zero and a symmetric part; the total Hessian has negative eigenvalues the cusps can stabilize, or the dynamics did not converge.
rigor: empirical
provenance: published
source: "[[geiger2019jamming]]"
locator: "Section V, Figure 7"
assumes: ["[[Hinge loss]]", "[[Inputs uniform on the sphere]]", "[[Exact minimizer of the training objective]]"]
unreported: []
shows: ["[[Hessian spectrum]]"]
uses: []
models: []
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let the training inputs be [[Inputs uniform on the sphere|uniform on the sphere]] of radius $\sqrt d$, the labels random $\pm 1$, and the fitted weights an [[Exact minimizer of the training objective|exact minimizer]] of the [[Hinge loss]] of a fully connected network near the transition. **The Hessian $H = H_{\mathrm{0}} + H_{\mathrm{p}}$ splits into a first part $H_{\mathrm{0}}$ whose spectrum has a delta peak at zero of weight $N - N_\Delta$, followed by a gap and a continuous part, and a second part $H_{\mathrm{p}}$ whose spectrum is symmetric and collapses when its eigenvalues are rescaled by the square root of the loss; the total Hessian has negative eigenvalues, which the cusps of the rectified linear units can stabilize, or which may indicate that the learning dynamics did not yet converge to a local minimum.** For the MNIST data the shapes are similar, except that the delta function in the spectrum of $H_{\mathrm{0}}$ is smeared.

```quote
Fig. 7 (c) shows the spectrum of $\mathcal{H}_{0}$ at the end of training for runs close to the jamming transition. As expected it is semi-positive definite, with a delta peak at $\lambda=0$ corresponding to $N-N_{\Delta}$ modes. It is followed by a gap and a continuous spectrum, as predicted near the jamming transition of particles if $N_{\Delta}<N$ [56] (which occurs for elliptic particles [40]). As the loss increases, $N_{\Delta}$ increases and the gap is reduced. Finally in Fig. 7 (d), the spectrum of $\cal H$ is shown. Interestingly the spectrum of the Hessian is not positive definite, but present some unstable modes. This phenomenon stems from our choice of ReLU activation function, which leads to cusps in the landscape as quantified in the C. Such cusps can stabilize directions that would be unstable according to the Hessian.
```

> [!notation]
> - $N$ — the number of parameters of the network, or of its effective degrees of freedom when the two differ.
> - $\Delta$ — the overlap of one training example, $\varepsilon$ minus the label times the output.
> - $\varepsilon$ — the margin the [[Hinge loss]] asks of every example.
> - $H_{\mathrm{0}}$ — the first part of the Hessian, the sum over unsatisfied examples of the outer product of the gradient of the overlap with itself.
> - $H_{\mathrm{p}}$ — the second part of the Hessian, the sum over unsatisfied examples of the overlap times the Hessian of the output.

## Method

The source computes the Hessian and its two parts at the end of each run, for runs close to the transition, and plots their spectra. The delta peak of $\mathcal{H}_0$ at zero has weight $N - N_\Delta$, the number of satisfied examples; the gap before its continuous part shrinks as the loss increases and $N_\Delta$ grows.

## Remarks

The spectrum of $\mathcal{H}_p$ being symmetric is the observation behind the conjecture that its fraction of negative eigenvalues stays finite, and the negative eigenvalues of the total Hessian are what the cusps of the activation function stabilize. For hyperbolic tangent activations the landscape is smooth, and the source finds only a few negative eigenvalues left after long training.
