---
type: result
summary: In a toy model of four orthogonal features, one of which fires only when another fires, a sparse autoencoder with four latents fires the parent latent only when the child is absent and puts the parent direction in the child latent.
rigor: empirical
provenance: published
source: "[[chanin2024absorption]]"
locator: "Section 3, Toy models of feature absorption"
shows: ["[[Feature absorption]]"]
assumes: ["[[Sparse autoencoder (definition)]]", "[[The sparse autoencoder reconstructs its input activation]]", "[[Mutually orthogonal features of unit norm]]", "[[A child feature never fires without its parent]]"]
unreported: [algorithm, initialization]
review: draft
---

The toy model has four true features, each a unit vector in $\mathbb{R}^{50}$, any two orthogonal. Feature 0 fires with probability 0.25, and features 1, 2 and 3 fire with probability 0.05 each, and every firing feature contributes its direction with magnitude 1 to the activation. A sparse autoencoder with four latents is trained on these activations.

With the four features firing independently, the autoencoder learns one latent per feature, and each decoder direction matches the true direction. When feature 1 is made to fire only when feature 0 fires, at the same rate of 5 per cent, the autoencoder instead learns an absorbing solution: latent 0 fires when feature 0 is active and feature 1 is not, and latent 1 fires on feature 1 with the direction of feature 0 added to its own. Latents 2 and 3 still recover features 2 and 3.

```quote
Figure 2(b) shows the encoder and decoder cosine similarities with the true features in the hierarchical co-occurrence setup. Here, we see a clear example of feature absorption. Latent 0 has learned a perfect representation of feature 0, but the encoder has a hole in its recall. Latent 0 fires if feature 0 is active but not feature 1. [...] In addition, we see that latent 1, which tracks feature 1, has absorbed the feature 0 direction. This results in latent 1 representing a combination of feature 0 and feature 1.
```

## Method

The four true features are random orthogonal unit vectors in $\mathbb{R}^{50}$, and each firing feature contributes its direction with magnitude 1.0. Feature 0 fires with probability 0.25 and the others with probability 0.05; in the hierarchical setup feature 1 fires only when feature 0 fires, at the same 5 per cent rate. The autoencoder has four latents, an $\ell_1$ coefficient of $3 \times 10^{-5}$ and a learning rate of $3 \times 10^{-4}$, and is trained on 100 million activations with SAELens. The paper compares the encoder and decoder cosine similarities with the true features in the two setups.

## Remarks

The paper reports the result as the cosine similarities between the learned and the true encoder and decoder directions, in its Figure 2. The proof in its Appendix A.2, [[Absorption lowers the sparse autoencoder loss for hierarchical features]], is what shows that the absorbing solution has the lower loss. The optimizer of the autoencoder is not named, so the algorithm is left unreported.

Appendix A.3 of the paper reports that the same pattern appears with variance in the firing magnitudes and with imperfect co-occurrence, where the parent latent fires weakly rather than not at all, which the paper calls partial absorption.
