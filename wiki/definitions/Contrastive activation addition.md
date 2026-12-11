---
type: definition
kind: procedure
axis: algorithm
summary: A steering vector computed as the mean, over pairs of positive and negative prompts, of the difference of the residual stream activations at one layer and one token position, added during inference at every position after the prompt.
source: "[[panickssery2024steering]]"
locator: "Section 3"
assumes: ["[[Activation steering]]"]
review: draft
---

**Contrastive activation addition** (CAA) computes a [[activation steering|steering vector]] from a dataset of contrast pairs: triples of a prompt with a positive completion and a negative completion, such as the same multiple-choice question answered with the letter for a factual answer and the letter for a hallucinatory one, so that the two prompts differ by one token. At one layer $l$ and one token position, the position of the answer letter, it takes the difference of the two activations of a pair and averages it over the dataset:

$$u = \frac{1}{|\mathcal{P}|} \sum_{i=1}^{|\mathcal{P}|} \bigl( h^{(l)}_{i,+} - h^{(l)}_{i,-} \bigr),$$

where $h^{(l)}_{i,+}$ is the activation at layer $l$ of the positive completion of the $i$-th pair, at the token position where the two completions differ.

During inference the vector is added at every token position after the user's prompt, with a positive or a negative multiplier. Because the two prompts of a pair differ only in the answer, the difference isolates the direction of the behaviour and cancels what the two share.

```quote
The key idea behind CAA is to generate a steering vector that can shift a language model’s output distribution towards a desired behavior during inference. We create these steering vectors using pairs of prompts: one prompt demonstrating the desired behavior and one prompt demonstrating the opposite. By taking the average difference between the language model’s activations on a set of paired prompts, we isolate the direction in the model’s latent space corresponding to the target behavior. [...] To construct a steering vector, we compute the difference in the language model’s activations at the position of the answer letter between all the positive and negative prompts. This method of extracting the difference vector is called Mean Difference (MD) and has been shown to produce steering vectors similar to other techniques like PCA (Tigges et al., 2023). [...] Once we have constructed a steering vector, we perform CAA by adding it to every token position of the generated text after the end of the initial prompt.
```

> [!notation]
> - $\mathcal{P}$ — the dataset of contrast pairs: a prompt with a positive and a negative completion.

## Remarks

The source writes the multiplier as a coefficient with either sign, and the layer as `L` in its equation; this note writes $\kappa$ in the definition above and $l$ for the layer, as the wiki does.

The source reports that the two completions are the answer letters A and B, so that the pair differs by one token. The earlier method of [[Activation addition]] takes the same difference from a single pair of prompts rather than an average over a dataset, and adds it at one sequence position rather than at every position after the prompt ([[turner2023steering]], Section 3).

The vector is a mean difference; the source notes that the mean difference has been shown to produce steering vectors similar to other techniques such as PCA (Tigges et al., 2023) (Section 3), and uses PCA of the same contrastive activations to visualise their linear separability (Section 3.2). The vector's magnitude is normalised across behaviours before the multiplier is applied, to standardise the scale between behaviours (Section 10).
