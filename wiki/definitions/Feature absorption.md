---
type: definition
kind: property
summary: A latent appears to track an interpretable feature but fails to fire on some of its cases, and a more specific latent fires there instead with a component of its direction.
source: "[[chanin2024absorption]]"
locator: "Appendix A.1, Glossary of Terms"
review: draft
---

**Feature absorption** is the property of a sparse autoencoder dictionary that a latent which appears to track an interpretable feature fails to fire on some of the cases in which that feature is present, while a more specific latent fires in its place and carries a component of the feature's direction. The failing latent is the one the paper calls the main latent, and the latent that fires instead is the absorbing latent.

```quote
A problematic form of feature splitting where a SAE latent appears to track an interpretable feature, but that latent has seemingly arbitrary exception cases where it fails to fire. Instead, a more specific latent "absorbs" the feature direction and fires in place of the main latent.
```

## Remarks

The paper separates absorption from splitting: in splitting, the general feature is tracked by several more specific latents, while in absorption the general latent remains and its exceptions are covered by a more specific latent, so that the dictionary fires one latent where the feature description predicts two. The paper calls absorption a problematic form of feature splitting.

A related case is **partial absorption**, which the paper reports in Appendix A.3: the general latent still fires, but weakly, and stops firing altogether when the magnitude of its feature falls below a threshold. The definition above is the full case, in which the general latent does not fire at all on the absorbed cases.
