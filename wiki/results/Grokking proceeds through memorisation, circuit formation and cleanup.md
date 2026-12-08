---
type: result
summary: The generalizing Fourier circuit of a one-layer transformer on modular addition is formed before test accuracy rises; the rise itself coincides with the removal of the memorising components.
rigor: empirical
provenance: published
source: "[[nanda2023progress]]"
locator: "Section 5.2 and Figure 7"
about: ["[[Grokking]]"]
review: draft
---

For the mainline model of [[Fourier multiplication algorithm for modular addition]], the [[Restricted and excluded loss|excluded and restricted losses]] divide training into three phases.

- **Memorisation (0 to about 1,400 epochs).** The excluded loss and the training loss both fall, while the test loss and the restricted loss stay high and the Fourier components remain spread out.
- **Circuit formation (about 1,400 to 9,400 epochs).** The excluded loss rises and the restricted loss begins to fall, while the training and test losses stay flat. The sum of squared weights falls, which the paper reads as weight decay moving the network from the memorising solution towards the Fourier algorithm.
- **Cleanup (about 9,400 to 14,000 epochs).** The restricted loss continues to fall, the test loss falls suddenly, and the sum of squared weights drops sharply. The Fourier components of the embedding and neuron-to-logit matrices become much sparser.

The rise in test accuracy therefore happens during cleanup, after the generalizing circuit has been formed. The paper reports the same three phases for four other random seeds, with the boundaries at different epochs.

## Method

The progress measures are computed on checkpoints of the mainline model, whose architecture and training are given in [[Fourier multiplication algorithm for modular addition]]. The excluded loss is measured on the training data after the key Fourier components of the logits are removed. The restricted loss is measured after every other Fourier component is removed. Sparsity is measured by the Gini coefficient of the norms of the Fourier components of the embedding matrix and of the neuron-to-logit map, and the sum of squared weights is recorded at each checkpoint.

## Remarks

The phase boundaries are read from one training run and differ between seeds. The excluded and restricted losses are defined for a model that already has a small set of key frequencies; they are not a general measure of progress for other tasks. The paper says that the circuit forms before grokking but does not prove that weight decay is what forms it.
