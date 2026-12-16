---
type: definition
kind: object
aliases: [MAE]
summary: "An encoder-decoder trained to reconstruct a randomly masked view of the input from the complementary visible view by a squared error."
axis: architecture
source: "[[zhang2022how]]"
locator: "Section 3.1, Eqs. (1)-(2)"
review: draft
---

A **masked autoencoder** takes an input $\bar{x} \in \mathbb{R}^{n \times s}$ of $n$ patches of size $s$, draws a random binary mask $M \in \{0,1\}^n$ with zeros of probability $\rho$ (the mask ratio), and splits the input into the two complementary views

$$x_1 = \bar{x}[M] \in \mathbb{R}^{n_1 \times s}, \qquad x_2 = \bar{x}[1-M] \in \mathbb{R}^{n_2 \times s},$$

where $n_1 = n(1-\rho)$ and $n_2 = n\rho$. An encoder $E$ maps the visible view $x_1$ to a latent representation, a decoder $D$ maps it back to the input space, and the model $h = D \circ E$ is fitted by the mean squared error

$$\mathcal{L}_{\mathrm{MAE}}(h) = \mathbb{E}_{\bar{x}}\,\mathbb{E}_{x_1,x_2\mid\bar{x}}\left\lVert D(E(x_1)) - x_2 \right\rVert^2 .$$

The source assumes that the decoder output is $\ell_2$-normalized, as in the original MAE paper.

```quote
We begin by introducing a mathematical formulation of MAE [15].
Given a natural image $\bar{x}$ from an unlabeled dataset ${\mathcal{D}}_{u}$,
we first reshape it into $n$ patches, denoted as $\bar{x}\in{\mathbb{R}}^{n\times s}$ where $s$ denotes the patch size (e.g., $16\times 16$ in ViT [10]). Then, we draw a random binary mask
$m\in\{0,1\}^{n}$ (drawing $0$ with probability $\rho$, i.e., the mask ratio), and obtain two complementary masked views of $\bar{x}$:

$$x_{1}=\bar{x}[m]\in{\mathbb{R}}^{n_{1}\times s},\quad x_{2}=\bar{x}[1-m]\in{\mathbb{R}}^{n_{2}\times s},$$

(1)

where $n_{1}=n(1-\rho),n_{2}=n\rho$ are integers satisfying $n=n_{1}+n_{2}$.
We denote this random masking process as drawing $x_{1},x_{2}$ from the joint distribution ${\mathcal{M}}(x_{1},x_{2}|\bar{x})$, whose marginal distributions are ${\mathcal{M}}_{1}(x_{1}|\bar{x})$ and ${\mathcal{M}}_{2}(x_{2}|\bar{x})$, respectively.
The MAE model $h=g\circ f$ is an encoder-decoder architecture, where an encoder $f$ maps inputs $x_{1}$ to a latent feature $z_{1}=f(x_{1})$, and a decoder $g$ maps the latent feature $z_{1}$ back to the pixel space to reconstruct the complementary target view $x_{2}$. Specifically, MAE adopts a simple mean square error (MSE) loss:

$${\mathcal{L}}_{\text{MAE}}(h)=\mathbb{E}_{\bar{x}}\mathbb{E}_{x_{1},x_{2}|\bar{x}}\left\|g(f(x_{1}))-x_{2}\right\|^{2},$$

(2)

where the decoder output $\hat{x}_{2}=h(x_{1})=g(f(x_{1}))$ is assumed to be $l_{2}$-normalized following the original paper of MAE saying that normalized target $x_{2}$ yields better performance [15].
```

> [!notation]
> - $\bar{x}$ — the original input, arranged as $n$ patches of size $s$.
> - $s$ — the size of one patch.
> - $M$ — the binary mask: an entry $0$ marks a masked patch, drawn with probability $\rho$; the source writes `m`.
> - $\rho$ — the mask ratio: the probability that a patch is masked, so $n_2 = n\rho$.
> - $x_1$ — the visible view $\bar{x}[M]$.
> - $x_2$ — the masked view $\bar{x}[1-M]$, the reconstruction target.
> - $E$ — the encoder mapping a visible view to a latent representation; the source writes `f`.
> - $D$ — the decoder; the source writes `g`.
> - $h$ — the encoder-decoder model $D \circ E$.
> - $\mathcal{L}_{\mathrm{MAE}}$ — the masked autoencoder reconstruction loss.

## Remarks
