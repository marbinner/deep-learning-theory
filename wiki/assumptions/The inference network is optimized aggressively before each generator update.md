---
type: assumption
summary: "The recognition model is optimized aggressively before each generator update, while the model, objective and parameterization stay those of the basic VAE."
axis: algorithm
source: "[[he2019lagging]]"
locator: "Abstract, Section 4, Section 6.1 and Section 6.5"
review: draft
---

The recognition model is optimized with extra inner updates on the current bound before each generator update, with the switch depending on the model's current mutual information between latent and observation. The model, the objective (the standard evidence lower bound) and the parameterization are unchanged from basic VAE training. In the experiments, the text models are optimized with SGD and the image models with Adam.

```quote
Based on this observation, we propose an extremely simple modification to VAE training to reduce inference lag: depending on the model’s current mutual information between latent variable and observation, we aggressively optimize the inference network before performing each model update. [...] We use 32-dimensional ${\mathbf{z}}$ and optimize ELBO objective with SGD for text and Adam (Kingma & Ba, 2015) for images.
```

## Remarks

The source's Algorithm 1 updates an aggressive flag after each generator update as discussed in Section 4.2; there, the aggressive phase is stopped when the mutual information between latent variable and observation, computed on the validation set every epoch, stops climbing. In the implementation, the inner loop is stopped when the ELBO objective stays the same or decreases across 10 iterations (Section 6.5). A fixed budget of inner loop updates is explored separately and stops the loop when the budget is reached (Section 6.5).
