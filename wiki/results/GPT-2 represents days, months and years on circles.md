---
type: result
summary: In GPT-2, sparse autoencoders find irreducible two-dimensional circular features for days, months and years, arranged in order around a circle.
rigor: empirical
provenance: published
source: "[[engels2024not]]"
locator: "Section 4"
assumes: ["[[Causal language modeling on natural text]]", "[[Next-token prediction on text]]"]
unreported: [data, initialization, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Linear representation hypothesis]]"]
review: draft
---

In GPT-2, sparse autoencoders find features that are two-dimensional rather than one-dimensional: the activations of the days of the week, of the months of the year and of the years of the twentieth century lie on circles, in order around the circle. The first principal component of each such cluster is an intensity direction, which appears as the radius of the circle; the circle is usually in the next two components. The paper's separability and mixture tests rank these circles among the features that score highest on its two measures of irreducibility: high separability and a low mixture index.

```quote
Strikingly, we reconstruct irreducible multi-dimensional features that are interpretable circles: in GPT-2, days, months, and years are arranged circularly in order (see Fig. 1).
```

## Method

The sparse autoencoders are one-layer dictionaries trained on the residual stream of GPT-2, with an $L_0$ sparsity penalty relaxed to $L_p$. The dictionary elements are clustered by cosine similarity, and each cluster's reconstruction is projected onto its leading principal components; a cluster is called an irreducible two-dimensional feature when the projected point cloud has a high separability index and a low mixture index. The GPT-2 autoencoders are the ones trained by Bloom (2024), which the source uses for every layer, and the source does not report the text they were trained on.

## Remarks

The paper describes the features as multi-dimensional and calls them linear in the sense that they lie in a low-dimensional linear subspace; what they are not is one-dimensional. It says that its definitions of irreducible features are statistical rather than intervention-based, and that it is unclear whether the multi-dimensional superposition hypothesis is the best description of the representations that models use.

The paper reports that GPT-2 gets trivial accuracy on the calendar tasks, although the circles are present (Section 5).

The paper finds the same kind of circle for days and months in Mistral 7B, without the years: [[Mistral 7B represents days and months on circles]].
