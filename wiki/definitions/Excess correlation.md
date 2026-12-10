---
type: definition
kind: quantity
summary: "The mean maximum correlation of a neuron's activations with those of other models, minus the same maximum for a randomly rotated layer."
source: "[[gurnee2024universal]]"
locator: "Equations (2) and (3), Section 4.1"
review: draft
---

The **excess correlation** $\varrho_i$ of a neuron $i$ is the mean, over the other models $A$ of a set $\mathcal{M}$, of the maximum Pearson correlation $\rho_{ij}$ between the activations of $i$ and the activations of a neuron $j$ of $A$, minus the maximum correlation $\bar\rho_{ij}$ between the activations of $i$ and an element $j$ of the same layer of $A$ after that layer has been multiplied by a random Gaussian matrix.

$$\varrho_i=\frac{1}{\lvert\mathcal{M}\rvert}\sum_{A\in\mathcal{M}}\Bigl(\max_{j\in N(A)}\rho_{ij}-\max_{j\in N_{\mathrm{rot}}(A)}\bar\rho_{ij}\Bigr)$$

The rotated layer is the baseline: it has no neuron-aligned basis, so subtracting its maximum controls for the correlation that any neuron can reach with some direction of another model whatever the basis, and only correlation that depends on the neuron basis counts as universality. The two correlations are computed over the same corpus of inputs, and the source calls a neuron universal when its excess correlation is above $0.5$.

```quote
For a set of models $M$ we define the excess correlation of neuron $i$ as the difference between the mean maximum correlation across models and the mean maximum baseline correlation in the rotated basis:
```

> [!notation]
> - $\varrho_i$ — the excess correlation of neuron $i$.
> - $\rho_{ij}$ — the Pearson correlation of the activations of neurons $i$ and $j$ over a corpus.
> - $\bar\rho_{ij}$ — the same correlation for neuron $i$ and element $j$ of a layer multiplied by a random Gaussian matrix.
> - $\mathcal{M}$ — the set of models compared with the model of neuron $i$.
> - $A$ — a model in $\mathcal{M}$.
> - $N(A)$ — the set of neurons of the model $A$.
> - $N_{\mathrm{rot}}(A)$ — the elements of a layer of the model $A$ after multiplication by a random Gaussian matrix.

## Remarks

- The source writes `\varrho_{i}` for the excess correlation and `\rho^{a,m}_{i,j}` for the correlation of a neuron of model `a` with a neuron of model `m`; this note writes the models as $A$ and the correlation as $\rho_{ij}$.
- The source subtracts the maximum over a layer whose activations have been multiplied by a random Gaussian matrix, which it calls an approximate rotation, rather than over a random neuron, so that the baseline has the same correlation structure as a layer without a privileged basis.
- A threshold of $0.5$ is a choice: the source says that there is no principled threshold at which a neuron should be deemed universal.