---
type: assumption
axis: architecture
summary: The score model at one noise level is minus its input minus one neuron whose weight vector is used both to read the input and to write the output.
source: "[[bardone2026theory]]"
locator: "Section 3.3, Eq. (7)"
architectures: ["[[Diffusion models]]"]
review: draft
---

At one fixed noise level the score of the noised data is modelled by

$$s_w(x) = -x - \varphi(w^\top x)\, w ,$$

where $w \in \mathbb{S}^{d-1}$ is the only trainable parameter and $\varphi$ is a fixed activation. The term $-x$ is the exact score of a standard Gaussian. The neuron has to supply what the data have beyond it, and it can do so only along the direction $w$.

```quote
We consider the simplest architecture that is able to learn the score of a MCM with one non-Gaussian spike (the explicit derivation of the target score is in appendix B.4). The denoiser takes the form of a rank-1 non-linear autoencoder with a skip connection:
```

> [!notation]
> - $s_w$ — the score model with weight vector $w$, at the fixed noise level.

## Remarks

- The weight $w$ is a direction in the input space that is learned, so a denoiser of this kind learns a feature. It is not a readout on fixed features.
- One neuron can represent one direction. It cannot hold two planted directions at the same time, and it cannot store a training set.
- The source writes the activation `σ`; this note writes $\varphi$, because $\sigma$ is a standard deviation in this wiki.
