---
type: assumption
summary: "The discriminator receives its inputs with independent isotropic Gaussian noise of standard deviation sigma added, so it compares the noised data and generator distributions."
axis: data
source: "[[arjovsky2017towards]]"
locator: "Section 3 and Theorem 3.2"
review: draft
---

Before the discriminator evaluates a sample $x$, an independent noise vector $\varepsilon$ drawn from $\mathcal{N}(0, \sigma^2 I_d)$ is added to it. The discriminator therefore sees the distributions of the data and of the generator's samples convolved with this Gaussian noise, rather than the original distributions.

```quote
Something we can do to break the assumptions of these theorems is add continuous noise to the
inputs of the discriminator, therefore smoothening the distribution of the probability mass.

[...]

Let $\mathbb{P}_{r}$ and $\mathbb{P}_{g}$ be two distributions with support on $\mathcal{M}$ and $\mathcal{P}$
respectively, with $\epsilon\sim\mathcal{N}(0,\sigma^{2}I)$.
```

> [!notation]
> - $\varepsilon$ — the Gaussian noise vector added to each input of the discriminator; the source writes it `\epsilon`.
> - $\gamma_\varepsilon$ — the density of that noise vector; the source writes it `P_{\epsilon}`.

## Remarks

- This is the device of Section 3 of [[arjovsky2017towards]], stated there to break the assumptions of the earlier theorems by smoothing the distribution of probability mass; Theorem 3.1 of the source proves that adding an absolutely continuous noise variable makes the resulting distribution absolutely continuous, and Theorem 3.2 takes the two distributions with Gaussian noise of the same variance added.
- The noise is added to the inputs of the discriminator, not to the generator's output as a permanent part of the model; in Theorem 3.2 the generator is evaluated at its own un-noised samples while the discriminator's optimal function is taken between the noised distributions.
- The amount of noise is a standard deviation $\sigma$, the wiki's symbol for a standard deviation; larger noise spreads both distributions more widely and changes the weights in the gradient formula of [[The Gaussian-smoothed generator gradient pulls toward data and pushes from generated samples]].
