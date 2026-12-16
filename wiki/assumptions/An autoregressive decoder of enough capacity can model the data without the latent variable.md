---
type: assumption
summary: "The decoder is an autoregressive conditional distribution with enough capacity to represent the data distribution without using the latent variable."
axis: architecture
source: "[[chen2017variational]]"
locator: "Section 2.2"
review: draft
---

The decoder $P_\theta(x \mid z)$ is an autoregressive conditional distribution with enough capacity to model the data distribution without using the latent variable $z$; the source's example is an RNN autoregressive decoder, which can represent any joint distribution over the observation. Thus the decoder can attain the data likelihood while making the latent uninformative.

```quote
And it’s exactly the case when a powerful decoding distribution is used like an RNN autoregressive distribution, which given enough capacity is able to model arbitrarily complex distributions. Hence
there exists a preference of information when a VAE is optimized: information that can be modeled
locally by decoding distribution p ( x | z ) without access to z will be encoded locally and only the
remainder will be encoded in z .
```

> [!notation]
> - $P_\theta$ — the decoder: the conditional density of the observation given the latent variable, with parameters $\theta$.
> - $z$ — the latent variable.

## Remarks

This condition restricts the architecture: it says that the decoder alone can match the data distribution. It does not require the approximate posterior to be exact or the bound to be optimized by any particular algorithm.
