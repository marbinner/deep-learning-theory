---
type: definition
kind: procedure
summary: APD decomposes a trained network's parameter vector into a sum of parameter components, trained with an attribution-based sparse forward pass and three losses — faithfulness, minimality and simplicity.
axis: algorithm
source: "[[braun2025apd]]"
locator: "Section 2"
review: draft
---

**Attribution-based Parameter Decomposition (APD)** finds the parameters of a trained network by decomposing its parameter vector $\theta^\star$ into a sum of $C_{\mathrm{comp}}$ parameter components,

$$\theta^\star \approx \sum_{k=1}^{C_{\mathrm{comp}}} \mathrm{P}_k,$$

and training the components with three losses. Gradient attributions estimate the causal importance of each component on a datapoint; the top-$k$ most attributed components are summed into a sparse forward pass trained to match the target model's output, which is the minimality loss; a Schatten-$p$ penalty on the singular values of the active components' weight matrices pushes each component towards low rank, which is the simplicity loss; and the faithfulness loss is the mean squared error between the target's parameters and the sum of the components. The coefficients of the three losses are set per experiment.

```quote
We decompose a network's parameters $\theta^{*}_{l,i,j}$, where $l$ indexes the network's weight matrices and $i,j$ index rows and columns, by defining a set of $C$ parameter components $P_{c,l,i,j}$. Their sum is trained to minimize the mean squared error (MSE) with respect to the target network's parameters, $\mathcal{L}_{\text{faithfulness}}=\text{MSE}(\theta^{*},\sum^{C}_{c=1}P_{c})$.
```

> [!notation]
> - $C_{\mathrm{comp}}$ — the number of parameter components this decomposition uses.
> - $\mathrm{P}_k$ — the $k$-th parameter component, a vector in parameter space; the source writes it `P_{c}`, indexing the components with `c`, which here is the registry's index $k$, an index whose range the text says.

## Remarks

- The optimizer and the learning-rate schedule are part of each experiment's settings and are not fixed by the method: the source trains the toy models of superposition and of compressed computation with Adam, and the target models with AdamW.
- [[bushnaq2025spd]] replace this algorithm with one that starts from rank-one subcomponents localized in single layers and needs no simplicity term; it is not a condition this wiki states.
