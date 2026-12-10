---
type: definition
kind: procedure
axis: algorithm
summary: Training that feeds the model the true previous token with a probability which decays over training, and a token from the model itself otherwise.
source: "[[bengio2015scheduled]]"
locator: "Section 2.4"
review: draft
---

**Scheduled sampling** is the training procedure that, at each token, feeds the model the true previous token with probability $\beta_i$ and a token from the model's own distribution with probability $1-\beta_i$, where the probability of the true token decays over training. At $\beta_i = 1$ it is teacher forcing, and at $\beta_i = 0$ the model reads only its own output, as it does at inference. The paper calls it a curriculum that moves training from one to the other.

```quote
The main difference between training and inference for sequence prediction tasks when predicting token $y_{t}$ is whether we use the true previous token $y_{t-1}$ or an estimate $\hat{y}_{t-1}$ coming from the model itself. We propose here a sampling mechanism that will randomly decide, during training, whether we use $y_{t-1}$ or $\hat{y}_{t-1}$. Assuming we use a mini-batch based stochastic gradient descent approach, for every token to predict $y_{t}\in Y$ of the $i^{th}$ mini-batch of the training algorithm, we propose to flip a coin and use the true previous token with probability $\epsilon_{i}$, or an estimate coming from the model itself with probability $(1-\epsilon_{i})$
```

> [!notation]
> - $\beta_i$ — the probability, at training step $i$, that the true previous token is used as input.

## Remarks

- The source writes the probability as `ε_i`; this note writes it $\beta_i$, and the index $i$ is the training step, in the wiki's convention for an index below the symbol.
- The estimate of the previous token is either a sample from the model's distribution or its most probable token (Section 2.4), and the paper says that flipping the coin once per sequence instead of once per token was as poor as training always on the model's own samples (Section 4.1).
- The schedule is a choice of the procedure, not of the model: the loss and the architecture are those of teacher forcing, and only the input of each step changes.
