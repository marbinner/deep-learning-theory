---
type: result
summary: The generalizing Fourier circuit of a one-layer transformer on modular addition is formed before test accuracy rises; the rise itself coincides with the removal of the memorising components.
rigor: empirical
provenance: published
source: "[[nanda2023progress]]"
locator: "Section 5.2 and Figure 7"
supports: ["[[Grokking occurs when a slowly learned generalising circuit is more norm-efficient than the memorising one]]"]
about: ["[[Grokking]]", "[[Origin of abrupt capability transitions]]"]
review: draft
---

For the mainline model of [[Fourier multiplication algorithm for modular addition]], the [[Restricted and excluded loss|excluded and restricted losses]] divide training into three phases.

- **Memorisation (0 to about 1,400 epochs).** The excluded loss and the training loss both fall, while the test loss and the restricted loss stay high and the Fourier components remain spread out.
- **Circuit formation (about 1,400 to 9,400 epochs).** The excluded loss rises and the restricted loss begins to fall, while the training and test losses stay flat. The sum of squared weights falls, which the paper reads as evidence that circuit formation likely happens due to weight decay.
- **Cleanup (about 9,400 to 14,000 epochs).** The excluded loss plateaus, the restricted loss continues to fall, the test loss falls suddenly, and the sum of squared weights drops sharply. The Fourier components of the embedding and neuron-to-logit matrices become much sparser.

The rise in test accuracy therefore happens during cleanup, after the generalizing circuit has been formed. The paper reports the same three phases for four other random seeds, with the boundaries at different epochs.

```quote
We find that training splits into three phases, which we call the memorization, circuit formation, and cleanup phases. [...] Memorization (Epochs 0k–1.4k). We first observe a decline of both excluded and train loss, with test and restricted loss both remaining high and the Gini coefficient staying relatively flat. [...] Circuit formation (Epochs 1.4k–9.4k). In this phase, excluded loss rises, sum of squared weights falls, restricted loss starts to fall, and test and train loss stay flat. [...] Cleanup (Epochs 9.4k–14k). In this phase, excluded loss plateaus, restricted loss continues to drop, test loss suddenly drops, and sum of squared weights sharply drops.
```

## Method

The progress measures are computed on checkpoints of the mainline model, whose architecture and training are given in [[Fourier multiplication algorithm for modular addition]]. The excluded loss is measured on the training data after the key Fourier components of the logits are removed. The restricted loss is measured after every other Fourier component is removed. Sparsity is measured by the Gini coefficient of the norms of the Fourier components of the embedding matrix and of the neuron-to-logit map, and the sum of squared weights is recorded at each checkpoint.

## Remarks

- On [[Origin of abrupt capability transitions]]: in the setting of the open problem's second question — a jump during training on the axis of training steps — the excluded and restricted losses measure an intermediate quantity at the step at which the jump is reported: in a one-layer transformer on modular addition with weight decay, the generalizing Fourier circuit is already formed before test loss falls suddenly, and the sudden drop coincides with the shedding of the memorising solution, so the abruptness is in the model's computed solution changing rather than in a metric, and the change is located between two phases that the progress measures separate.
- The phase boundaries are read from one training run and differ between seeds. The excluded and restricted losses are defined for a model that already has a small set of key frequencies; they are not a general measure of progress for other tasks. The paper says that the circuit forms before grokking but does not prove that weight decay is what forms it.
- What this result supports in [[Grokking occurs when a slowly learned generalising circuit is more norm-efficient than the memorising one]] is that there is a generalizing circuit and that it grows long after the training set is fitted. It does not measure how much norm either circuit needs for its logits, and an account by the total norm fits the fall of the squared weights as well.
- This result is not listed as support for [[On algorithmic tasks test accuracy waits for a structured representation that fitting the training set does not need]]. The structure grows after the training set is fitted, as that account says. But the test accuracy rises only in the cleanup phase, after the circuit has formed (Section 5.2), so the completion of the structure does not set the time of the rise.
