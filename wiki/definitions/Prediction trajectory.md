---
type: definition
kind: quantity
summary: The sequence of next-token distributions that a lens reads from the layers of a transformer, one for each layer, from the first to the last.
source: "[[belrose2023tuned]]"
locator: "Section 1"
review: draft
---

A **prediction trajectory** of a transformer language model on an input $x$ is the sequence

$$q_1(\cdot \mid x),\; q_2(\cdot \mid x),\; \dots,\; q_L(\cdot \mid x)$$

of distributions over the vocabulary that the [[Logit lens|logit lens]], or any other lens, reads from the hidden states of the model, one for each layer. Its earlier terms are what the model would say if the later layers left its state unchanged, and with the [[Logit lens|logit lens]] its last term is the model's own distribution over the next token when the lens reads the final state; the source also evaluates a variant that leaves the last transformer block out, whose last term is the model with that block removed. A trajectory is therefore a quantity of the model and the lens together: the layers are the model's, and the rule that decodes each state is the lens's.

```quote
We decode these latent predictions through early exiting, converting the hidden state at each intermediate layer into a distribution over the vocabulary. This yields a sequence of distributions we call the prediction trajectory, which exhibits a strong tendency to converge smoothly to the final output distribution, with each successive layer achieving lower perplexity.
```

## Remarks

- The source introduces the trajectory with the logit lens and reports the tendency for it to converge smoothly to the final distribution, with each successive layer of lower perplexity; the [[Tuned lens]] gives a trajectory of the same shape from a different decoder.
- A trajectory is compared with the model's final distribution by a divergence between two distributions at one layer, such as the Kullback–Leibler divergence, or summarized over the layers, as when the source uses the trajectory of a prompt as a feature vector for outlier detection.
- The quantity is not a function of the input alone: two lenses give two trajectories on the same input, and the note that a result names says which lens was used.
