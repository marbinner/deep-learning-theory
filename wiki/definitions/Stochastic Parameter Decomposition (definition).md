---
type: definition
kind: procedure
summary: SPD decomposes each weight matrix into rank-one subcomponents with learned causal importance functions, trained with a stochastic-reconstruction loss and minimality losses, then clusters co-activating subcomponents into components.
axis: algorithm
source: "[[bushnaq2025spd]]"
locator: "Section 2"
review: draft
---

**Stochastic Parameter Decomposition (SPD)** finds the parameters of a trained network by decomposing each of its weight matrices $W^{1}, \dots, W^{L}$ into a sum of $C_{\mathrm{sub}}$ rank-one subcomponents,

$$W^{l} \approx \sum_{c=1}^{C_{\mathrm{sub}}} U^{l}_{c} V^{l\top}_{c},$$

and training them with three losses. A causal importance function $g^{l}_{c}(x) \in [0,1]$ predicts how ablatable each subcomponent is on a datapoint; subcomponents are masked by random scalars drawn uniformly from the interval between the subcomponent's importance and $1$, and a stochastic-reconstruction loss trains the masked model to approximate the target's output for the sampled masks. An importance-minimality loss trains as few subcomponents as possible to be causally important, and a layerwise loss trains each subcomponent to be important on the layers it is in. The coefficients of the losses are hyperparameters tuned per model.

```quote
We train a causal importance function to predict the causal importance $g_{i}\in[0,1]$ of subcomponent $i$ for computing the model's output on a given datapoint and use the predicted causal importances to ablate unimportant subcomponents by random amounts by masking them multiplicatively with a random scalar sampled from a uniform distribution $\mathcal{U}(g_{i},1)$. We train a model that is parametrized by the sum of these randomly masked subcomponents to compute the same output as the target model.
```

> [!notation]
> - $C_{\mathrm{sub}}$ — the number of subcomponents each layer's matrix is decomposed into.
> - $c$ — an index over the subcomponents, from $1$ to $C_{\mathrm{sub}}$.
> - $U^{l}_{c}$, $V^{l}_{c}$ — the two vectors whose outer product is the $c$-th subcomponent of the matrix $W^{l}$.
> - $g^{l}_{c}(x)$ — the causal importance of the $c$-th subcomponent of the matrix $W^{l}$ on the datapoint $x$: how ablatable it is.

## Remarks

- The subcomponents are not full parameter components: the ones that co-activate are clustered into parameter components afterwards, and the source clusters them by hand in its toy models because the ground truth is known.
- [[braun2025apd]] decompose the whole parameter vector into full-rank components with an attribution-based sparse forward pass; that algorithm is [[Attribution-based Parameter Decomposition (definition)]], not a condition this wiki states.
