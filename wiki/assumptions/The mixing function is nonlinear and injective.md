---
type: assumption
summary: The mixing function is injective and nonlinear, so the observations are an injective nonlinear image of the latent variables.
axis: architecture
source: "[[khemakhem2020variational]]"
locator: "Section 3.1, Eq. (6)"
review: draft
---

The mixing function of the latent-variable model, the map from the latent variable to the observation, is injective and nonlinear. The observations are therefore an injective nonlinear image of the latent variables.

```quote
We assume that the function $\mathbf{f}:\mathbb{R}^{n}\rightarrow\mathbb{R}^{d}$ is injective; but apart from injectivity it can be an arbitrarily complicated nonlinear function.
```

## Remarks

The source states the assumption for the generative model of Eq. (6), and Section 2.3 uses the same model to show that an unconditional prior leaves the latents unidentifiable when the mixing is nonlinear. The condition restricts the `architecture`, the class of functions that the model can represent: it asks for a nonlinear function, so a linear mixing function is outside its scope.
