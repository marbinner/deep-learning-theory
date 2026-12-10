---
type: definition
kind: procedure
axis: algorithm
summary: A steering vector computed as the difference of the activations of two prompts that differ in one property, rescaled by a coefficient and added at one position of the forward pass.
source: "[[turner2023steering]]"
locator: "Section 3"
assumes: ["[[Activation steering]]"]
review: draft
---

**Activation addition** computes a [[activation steering|steering vector]] from a single pair of prompts, one that has the property to be added and one that has its opposite—"Love" and "Hate", or a sentence about weddings and the same sentence without them. It runs a forward pass on each, records the activations at the same layer and position, takes their difference, and adds the difference, rescaled by a coefficient, to the residual stream of the user's prompt at one position. The forward pass then continues from the modified activation.

```quote
To obtain a steering vector, we perform a forward pass on each prompt, record the activations at the given location in each pass, take the difference [...] and then finally rescale this difference in activations by an ‘injection coefficient’ [...] To steer, we add the resulting activation vector to the input of layer $l$ and allow the forward pass to continue, and so obtain our steered output.
```

## Remarks

The source calls the coefficient the injection coefficient and writes it `c`; this note writes $\kappa$, as [[Activation steering]] does. The source chooses the layer and the coefficient by a grid search, reports that a coefficient of magnitude less than 15 is typical, and adds the vector at one sequence position rather than at every position (Section 3 and Appendix C).

The source presents the method as needing only forward passes and a single pair of prompts, reports that it iterated over contrast pairs to find ones that work, and gives examples that fail in an appendix (Sections 4 and 5). [[Contrastive activation addition]] averages the same difference over a dataset of pairs; the source of that method says that averaging reduces the noise in the vector ([[panickssery2024steering]], Section 2).
