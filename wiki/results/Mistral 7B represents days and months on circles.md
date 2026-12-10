---
type: result
summary: In Mistral 7B, the days of the week and the months of the year lie on circles, and intervening on the circular subspace changes the model's answer to calendar questions.
rigor: empirical
provenance: published
source: "[[engels2024not]]"
locator: "Sections 4 and 5"
assumes: ["[[Pile and Alpaca text]]", "[[Causal language modeling on natural text]]", "[[Next-token prediction on text]]", "[[The Mistral sparse autoencoders are trained by AdamW]]"]
unreported: [initialization]
architectures: ["[[Transformers]]"]
about: ["[[Linear representation hypothesis]]"]
review: draft
---

In Mistral 7B, the sparse autoencoder trained on layer 8 of the residual stream finds two-dimensional circular features for the days of the week and for the months of the year, in order around the circle. The paper reports that the circular subspace is causally implicated in computing the model's answer to questions of the form "two days from Monday is", and that intervening on the subspace changes the answer that the model gives.

```quote
Strikingly, we reconstruct irreducible multi-dimensional features that are interpretable circles: [...] in Mistral 7B, days and months are arranged circularly in order (see Fig. 15). [...] The main takeaway from Fig. 6 is that circular subspaces are causally implicated in computing $\gamma$, especially for Weekdays.
```

## Method

The sparse autoencoders are one-layer dictionaries trained on the residual stream of Mistral 7B at layers 8, 16 and 24, on more than a billion tokens from a subset of the Pile and of Alpaca, with an $L_0$ sparsity penalty relaxed to $L_p$; they are trained by AdamW with weight decay $10^{-3}$ and learning rate $0.0002$ with a linear warm-up, and with dead-feature resampling five times. The paper runs the clustering that finds the circular features on the layer-8 autoencoder only, because it has clustering results for that layer alone; the dictionary elements are clustered by cosine similarity, and each cluster's reconstruction is projected onto its leading principal components. A cluster is called an irreducible two-dimensional feature when the projected point cloud has a high separability index and a low mixture index. The intervention replaces the projection of a hidden state onto the circle's subspace with the point of the circle that corresponds to another day or month, and leaves the other dimensions at their average.

## Remarks

The source writes the target token as `\gamma` and the day or month token as `\alpha`; the statement names them in words, and the circle is two-dimensional, usually in the plane of the second and third principal components.

The paper reports the same kind of circle in GPT-2, where it also finds a circle for years: [[GPT-2 represents days, months and years on circles]]. It reports the calendar answers there as at chance, although the circular representation is present.
