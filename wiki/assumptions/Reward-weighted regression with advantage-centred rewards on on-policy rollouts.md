---
type: assumption
summary: "Training is iterative reward-weighted regression on on-policy multi-turn rollouts, with the exponentiated rewards centred on the mean over the attempts of one prompt."
axis: algorithm
source: "[[qu2024recursive]]"
locator: "Section 4.2"
review: draft
---

The parameters are found by weighted supervised regression on rollouts of the current model: each response is fitted with a weight that grows exponentially in its reward, the rewards centred on the mean value averaged across all attempts on a given prompt, an advantage-weighted form the paper says avoids a "rich-gets-richer" bias towards easy problems. The collection of rollouts, the relabelling and the regression are repeated for a number of iterations, each starting from the base model and training on the data of all iterations so far.

```quote
In particular, we perform a weighted supervised regression, where the weights are given by the exponential transformation of the reward values in $\tilde{\mathcal{D}}$. [...] To address this issue, we apply a slight modification to Equation 4.6 and center the exponentiated rewards around the mean value averaged across all attempts on a given prompt, akin to advantage-weighted regression [34]. We find that the use of advantages in place of rewards helps us avoid the “rich-gets-richer” phenomenon with easy problems.
```

> [!notation]
> - $\tau$ — the temperature of the exponential weight: it expands or narrows the difference between the weights of good and bad actions.

## Remarks

- The rollouts are on-policy: each iteration unrolls the current model on the problems of the dataset ([[qu2024recursive]], Section 4.2; [[Correction traces built from the learner's own attempts]]).
- The improved response that relabels each state comes either from best-of-N sampling of the learner itself (self-distillation) or from a more capable teacher model (distillation) (Section 4.2).
- The paper states that any offline RL approach can be used on these data, and adopts this weighted regression for simplicity (Section 4.2); the objective it writes as Equation 4.6 is the reward-weighted log-likelihood of the relabelled responses.