---
type: definition
kind: object
summary: A pair of networks trained against each other, a generator that maps a noise vector to a sample and a discriminator that scores how likely an input is real.
axis: architecture
source: "[[goodfellow2014generative]]"
locator: "Section 3"
review: draft
---

A **generative adversarial network** is a pair of differentiable networks. The **generator** $g$ maps a latent vector $z$, drawn from a fixed prior on a latent space $\mathcal{Z}$, to a sample $g(z)$ in the data space $\mathcal{X}$; the distribution of $g(z)$ is written $\mathcal{G}$. The **discriminator** $D$ maps a point of $\mathcal{X}$ to a number in $[0,1]$, which it is trained to read as the probability that the point came from the data rather than from the generator. The data have distribution $\mathcal{D}$ on $\mathcal{X}$, with density $\rho$; when the generator's distribution has a density it is written $\rho_g$.

The definition fixes only that there are these two networks and what their outputs mean. It does not fix what computes them: the source takes both to be multilayer perceptrons, each with its own parameters (Section 3), and the results on [[Generative adversarial networks]] are about the pair of functions, whatever networks compute them. How the two are trained against each other is a matter of the objective, and the article states it separately.

> [!notation]
> - $g$ — the generator: the map from the latent space to the data space.
> - $D$ — the discriminator: the map from the data space to $[0,1]$.
> - $z$ — a latent vector, drawn from the prior.
> - $\mathcal{Z}$ — the latent space.
> - $\mathcal{G}$ — the distribution of the generator's samples $g(z)$.
> - $\rho$ — the density of a distribution with respect to Lebesgue measure; $\rho_g$ is that of the generator.

```quote
To learn the generator’s distribution $p_{g}$ over data $\bm{x}$, we define a prior on input noise variables $p_{\bm{z}}(\bm{z})$, then represent a mapping to data space as $G(\bm{z};\theta_{g})$, where $G$ is a differentiable function represented by a multilayer perceptron with parameters $\theta_{g}$. We also define a second multilayer perceptron $D(\bm{x};\theta_{d})$ that outputs a single scalar. $D(\bm{x})$ represents the probability that $\bm{x}$ came from the data rather than $p_{g}$. We train $D$ to maximize the probability of assigning the correct label to both training examples and samples from $G$. We simultaneously train $G$ to minimize $\log(1-D(G(\bm{z})))$:
```

## Remarks

- The source writes the generator `G`, the discriminator `D`, the latent vector `z`, the latent prior `p_z`, the data distribution `p_data` and the generator's distribution `p_g`. This note writes them $g$, $D$, $z$, $\mathcal{D}$ and $\mathcal{G}$, because $p$ is the number of parameters throughout the wiki.
- The two networks above are the architecture. The source's theoretical results are about the distributions the two maps induce, so they hold for any generator and discriminator with the stated properties; what the game is and what it optimizes is a separate definition.
- The discriminator's output is a probability, but nothing in the definition makes it a calibrated one: it is the quantity that the game is played over.
