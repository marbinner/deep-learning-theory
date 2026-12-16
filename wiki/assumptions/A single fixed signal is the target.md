---
type: assumption
summary: "One fixed signal is the target: the labels are its values at coordinate inputs sampled over its domain, with no label noise, and the network is fitted to that one signal."
axis: [data, target]
source: "[[sitzmann2020implicit]]"
locator: "Section 3"
review: draft
---

The training data are samples of one fixed signal $\Phi^\star$: each training input is a coordinate $x_i$ drawn over the domain of the signal, and its label is the value the signal takes there, with no noise added. The network is fitted to this one signal. Every quantity that describes the fit concerns how well the network reproduces $\Phi^\star$ at the sampled coordinates and their neighbourhoods, not an average over signals drawn from a distribution of signals. This is the setting of the experiments of [[sitzmann2020implicit]] in which one network parameterizes one image, one video, one audio signal or one wavefield, and of the fitting tasks of [[tancik2020fourier]].

```quote
The image defines a dataset $\mathcal{D}=\{(\mathbf{x}_{i},f(\mathbf{x}_{i}))\}_{i}$ of pixel coordinates $\mathbf{x}_{i}=(x_{i},y_{i})$ associated with their RGB colors $f(\mathbf{x}_{i})$. The only constraint $\mathcal{C}$ enforces is that $\Phi$ shall output image colors at pixel coordinates, solely depending on $\Phi$ (none of its derivatives) and $f(\mathbf{x}_{i})$, with the form $\mathcal{C}(f(\mathbf{x}_{i}),\Phi(\mathbf{x}))=\Phi(\mathbf{x}_{i})-f(\mathbf{x}_{i})$ which can be translated into the loss $\tilde{\mathcal{L}}=\sum_{i}\|\Phi(\mathbf{x}_{i})-f(\mathbf{x}_{i})\|^{2}$.
```

> [!notation]
> - $\Phi$ — the signal an implicit neural representation represents: a function of the input coordinates. $\Phi^\star$ is the target signal the data are samples of.

## Remarks

- The source's $\Phi$ is the function the network parameterizes, so the wiki keeps $\Phi$ for the signal and writes the network's function as $f(x;\theta)$; the source's $f$ in the quoted passage is the ground-truth signal of that experiment, which this wiki writes $\Phi^\star$.
- The source's constraint of its Equation (2) is more general than this condition: it lets the data be values of derivatives of the target and constraints other than exact agreement, and its loss of Equation (3) sums the residuals of the constraints over the domain. This condition names the case in which the labels are the values of the target itself; a result that supervises derivatives says so in its text.
- The condition says nothing about how the coordinates are distributed over the domain; [[Dense low-dimensional coordinate inputs]] is the condition on the inputs that the kernel analyses of [[tancik2020fourier]] use.
- A single signal is not drawn from a distribution of signals, so a result under this condition says nothing about averaging over tasks. The hypernetwork experiment of [[sitzmann2020implicit]], Section 4.4, trains on many signals at once through a latent code, which this condition does not cover.
