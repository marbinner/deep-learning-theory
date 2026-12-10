---
type: definition
kind: object
summary: "The predictor of a wide two-layer network trained to convergence by gradient flow: kernel regression with the network's limiting neural tangent kernel, the ReLU kernel for a ReLU activation."
source: "[[herrmann2024foundations]]"
locator: "Section 6, Kernel Spectrum"
review: draft
---

The **neural tangent kernel regression predictor** of a wide two-layer network is the kernel regression predictor with the kernel that the network's weights converge to as the width grows: for inputs $x$ and $x'$, it is the kernel regression function with the kernel the architecture converges to. For a linear activation the kernel is the dot product, $\kappa(x_1, x_2) = \langle x_1, x_2 \rangle$; for a ReLU activation it is

$$\kappa(x_1, x_2) = \lVert x_1 \rVert \lVert x_2 \rVert\, h\Big(\Big\langle \frac{x_1}{\lVert x_1 \rVert}, \frac{x_2}{\lVert x_2 \rVert}\Big\rangle\Big), \qquad h(u) = \frac{1}{\pi}\Big(u\big(\pi - \arccos(u)\big) + \sqrt{1 - u^2}\Big),$$

the ReLU kernel of the source, which it takes from Cho & Saul (2009) and Bietti & Bach (2020) — the arc-cosine kernel of that literature — with $h$ the profile of the kernel as a function of the cosine between the two inputs. In [[herrmann2024foundations]] the predictor is the object whose sensitivity to the amplification of each feature is computed, in place of a trained network.

```quote
Consider a two-layer network with the first layer having a possibly nonlinear activation function. When the width of this model gets large, learning of this model can be approximated by a kernel regression problem, with a given kernel function $k(.,.)$ that depends on the architecture and the activation function.
```

> [!notation]
> - $\kappa(x_1, x_2)$ — the limiting neural tangent kernel of the wide network on the two inputs; the source writes $k$ for it, and the wiki's $K$ is reserved for a general kernel.
> - $h$ — the profile of the ReLU kernel as a function of the cosine between the two inputs; the source approximates it by the quadratic $\widehat{h}(u) = \frac{815}{3072}(1 + u)^2$.
> - $u$ — the cosine between the two inputs, the argument of the profile $h$.

## Remarks

- The definition is the one of [[herrmann2024foundations]], written in the notation of this wiki; the source writes the profile of the ReLU kernel with its own symbols and derives the quadratic approximation in its Supplementary Materials.
- The predictor is what a wide network trained by gradient flow on the squared loss converges to pointwise ([[A wide ReLU network trained by gradient flow is the neural tangent kernel regression predictor]]), so the theorems that use it are statements about that limit, not about a finite trained network.
- The source's sensitivity analysis replaces the profile $h$ by the quadratic approximation $\widehat{h}$ to keep the integrals closed-form; the approximation is checked against the exact kernel in the source's Appendix I and does not change the trend it reports.