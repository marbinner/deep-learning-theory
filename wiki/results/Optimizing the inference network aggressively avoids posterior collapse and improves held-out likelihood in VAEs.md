---
type: result
summary: "On text and image density-estimation benchmarks, optimizing the inference network aggressively before each generator update avoids posterior collapse without annealing and improves held-out likelihood."
rigor: empirical
provenance: published
source: "[[he2019lagging]]"
locator: "Abstract, Sections 3, 4 and 6.2"
assumes: ["[[Evidence lower bound]]", "[[The inference network is optimized aggressively before each generator update]]", "[[Text and image density-estimation benchmarks]]", "[[Autoregressive LSTM and PixelCNN VAEs]]", "[[The LSTM parameters and embeddings are initialized uniformly at random]]"]
unreported: [target, regime]
models: []
architectures: ["[[Variational autoencoders]]"]
about: ["[[Latent variables ignored by a decoder]]"]
review: draft
---

In variational autoencoders with autoregressive decoders on [[Text and image density-estimation benchmarks|the Yahoo, Yelp and OMNIGLOT benchmarks]], training under [[The inference network is optimized aggressively before each generator update|aggressive inference-network updates]] on the standard [[Evidence lower bound|evidence lower bound]] avoids posterior collapse without annealing and outperforms strong autoregressive baselines on held-out likelihood. On a synthetic sequence task the source tracks posterior means and observes that in basic VAE training the approximate posterior lags behind the moving model posterior in early training and the run converges to the collapsed local optimum, whereas the aggressive inference updates bring the approximate posterior close to the model posterior and avoid collapse.

```quote
Based on this observation, we propose an extremely simple modification to VAE training to reduce inference lag: depending on the model’s current mutual information between latent variable and observation, we aggressively optimize the inference network before performing each model update. [...] our approach is able to avoid the problem of collapse that has plagued a large amount of previous work. Empirically, our approach outperforms strong autoregressive baselines on text and image benchmarks in terms of held-out likelihood, and is competitive with more complex techniques for avoiding collapse while being substantially faster.
```

## Method

The source trains a VAE on a synthetic discrete sequence task with a scalar latent and LSTM encoder and decoder, and on Yahoo and Yelp text with single-layer LSTM encoders and decoders and on OMNIGLOT images with a ResNet encoder and a 13-layer gated PixelCNN decoder, with a 32-dimensional latent (Sections 3, 6.1 and Appendix B). The reference training updates the generator and inference network together once per minibatch; the proposed procedure takes extra inference-network updates before each generator update, with the aggressive phase stopped when the validation mutual information stops climbing (Section 4.2) and the inner loop stopped when the ELBO objective stays the same or decreases across 10 iterations (Section 6.5); a fixed budget of inner updates is explored separately (Section 6.5). Held-out likelihood is measured by negative log likelihood estimated with 500 importance-weighted samples, and the source reports mutual information, KL divergence and active units with five random restarts (Section 6.1).

## Remarks

- The finding is empirical on the synthetic task and three benchmarks with the source's architectures and protocols; it is not a theorem about general nonlinear decoders or all optimizers. The source reports that its procedure is about two to three times slower than basic VAE training on its datasets and that sufficient inner iterations are needed (Sections 6.3 and 6.5).
- The source also reports that KL annealing alone still collapses in its experiments and that beta-VAE reaches larger mutual information at the cost of a large divergence between aggregate posterior and prior (Section 6.4, Figure 5). The comparison of posterior means on the synthetic task is a visualization and is not a proof of why the lag occurs (Section 3.2).
