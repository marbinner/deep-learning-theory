---
type: result
summary: "In the infinite model family limit, the ELBO and marginal likelihood cannot distinguish an autodecoder that ignores the latent from an autoencoder that uses it along the rate-distortion diagonal."
rigor: heuristic
provenance: published
source: "[[alemi2018fixing]]"
locator: "Section 2, discussion after Eq. (6)"
assumes: ["[[Evidence lower bound]]", "[[The model family is rich enough to have a rate-distortion segment of slope one]]"]
independent-of: [data, target, initialization, algorithm, regime]
models: []
architectures: ["[[Variational autoencoders]]"]
about: ["[[Latent variables ignored by a decoder]]"]
review: draft
---

In the rate-distortion view of a variational autoencoder, the [[Evidence lower bound|evidence lower bound]] is minus the sum of a distortion and a rate ([[alemi2018fixing]], Section 2). In the infinite model family limit, the optimal rate-distortion curve has a diagonal segment on which distortion plus rate equals the data entropy; its endpoints are the auto-encoding limit of zero distortion and the auto-decoding limit of zero rate, in which the latent carries no information and a sufficiently powerful decoder still reaches distortion equal to the data entropy ([[alemi2018fixing]], Section 2). The evidence lower bound alone, and the marginal likelihood it bounds, cannot distinguish between an autodecoder that makes no use of the latent variable and an autoencoder that makes large use of it, along that diagonal.

```quote
Note, however, that this objective does not distinguish between any of
the points along the diagonal of the optimal $RD$ curve,
all of which have $\beta=1$ and the same ELBO.
Thus the ELBO objective alone (and the marginal likelihood) cannot distinguish
between models that make no use of the latent variable (autodecoders)
versus models that make
large use of the latent variable and learn useful representations for
reconstruction (autoencoders), in the infinite model family,
as noted in Huszár (2017); Phuong et al. (2018).
```

## Derivation

The source writes the beta-weighted objective as distortion plus beta times rate and identifies the evidence lower bound with beta equal to one ([[alemi2018fixing]], Section 2, Eqs. (1)-(6)). It writes the weight as the derivative of distortion with respect to rate and states that the beta equal to one points lie on the diagonal of the optimal rate-distortion curve, where distortion plus rate is constant and equal to the data entropy, so all those points have the same evidence lower bound ([[alemi2018fixing]], Section 2). The source notes that for a model family rich enough to have a region of fixed slope, the beta-VAE objective cannot uniquely target any of those equivalently sloped points, and that fully exploring the frontier would require a different constraint (Section 2).

> [!notation]
> - $\beta$ — the weight of the rate term in the beta-weighted objective; the source writes it `\beta`.

## Remarks

- For a finite model family the source says the evidence lower bound targets a single point of the rate-distortion curve, the point with slope one, and where that point lies depends on the architecture and the relative powers of the encoder, decoder and marginal ([[alemi2018fixing]], Section 2). The statement above is about the infinite model family limit.
- In a toy binary latent model the source reports that an ELBO-trained VAE captures the data distribution yet gives the latent a rate of 0.0002 nats, whereas a target-rate model reaches 0.4999 nats and recovers the two latent clusters; the source says the true mutual information used to set the target rate is the only information leaked to that method ([[alemi2018fixing]], Section 4).
