---
type: result
summary: "If a variational autoencoder's decoder can model the data distribution without the latent variable, the optimal posterior equals the prior and the latent is ignored at the optimum of the bound."
rigor: heuristic
provenance: published
source: "[[chen2017variational]]"
locator: "Section 2.2"
assumes: ["[[Evidence lower bound]]", "[[An autoregressive decoder of enough capacity can model the data without the latent variable]]"]
independent-of: [data, target, initialization, algorithm, regime]
models: []
architectures: ["[[Variational autoencoders]]"]
about: ["[[Latent variables ignored by a decoder]]"]
review: draft
---

Consider a [[Variational autoencoder (definition)|variational autoencoder]] trained by maximizing the [[Evidence lower bound|evidence lower bound]], with a decoder satisfying [[An autoregressive decoder of enough capacity can model the data without the latent variable|the condition that it can model the data distribution without the latent variable]]. Then at an optimum of the bound the latent carries no information about the observation: the true posterior of the latent equals the prior, and an optimal recognition model sets the approximate posterior equal to the prior. The source calls this the information-preference property: information that the decoder can model locally without the latent is encoded locally, and only the remainder is encoded in the latent.

```quote
Once we understand the inefficiency of the Bits-Back Coding mechanism, it’s simple to realize why

sometimes the latent code z is not used: if the p ( x | z ) could model p data ( x ) without using informa-

tion from z , then it will not use z , in which case the true posterior p ( z | x ) is simply the prior p ( z ) 

and it’s usually easy to set q ( z | x ) to be p ( z ) to avoid incurring an extra cost D KL ( q ( z | x ) || p ( z | x )) .

And it’s exactly the case when a powerful decoding distribution is used like an RNN autoregressive

distribution, which given enough capacity is able to model arbitrarily complex distributions. Hence

there exists a preference of information when a VAE is optimized: information that can be modeled

locally by decoding distribution p ( x | z ) without access to z will be encoded locally and only the

remainder will be encoded in z .
```

## Derivation

The source derives the claim from the bits-back coding view of the variational bound: the expected code length of a variational autoencoder equals its negative bound, and the gap to the data entropy includes the divergence of the recognition model from the true posterior; if the decoder can model the data distribution without the latent, the true posterior equals the prior and setting the recognition model to the prior incurs none of that extra coding cost ([[chen2017variational]], Section 2.2). The source states this as an observation from the coding argument, not as a formal theorem about a finite network.

## Remarks

- The source emphasizes that information preference is an asymptotic view: it holds only when the variational lower bound can be optimized well, and the paper does not propose it as a replacement for free bits or KL annealing ([[chen2017variational]], Section 2.2). It is the route to [[Posterior collapse]] in the static-optimum sense, without a claim about the speed of an optimizer.
- In its experiments, the source trains a variational lossy autoencoder with a PixelCNN decoder and an autoregressive prior; on statically binarized MNIST its converged model has an expected KL of 13.3 nats (19.2 bits), compared with 37.3 bits for a matched factorized-decoder VAE ([[chen2017variational]], Section 4.1). Those are the source's measurements on its own architectures, not part of the statement above.
