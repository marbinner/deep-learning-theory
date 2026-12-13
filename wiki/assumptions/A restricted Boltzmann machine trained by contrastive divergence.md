---
type: assumption
summary: The machines are trained by contrastive divergence, one or ten thousand steps, as each source states.
axis: algorithm
source: "[[koch2020deep]]"
locator: "Section IV-A"
review: draft
---

A [[Restricted Boltzmann machine (definition)]] is trained by contrastive divergence: the expectations under the model are approximated by the Gibbs sampling procedure the source describes, and the weights and biases are updated a number of steps the source states. A stack of machines is trained one layer at a time, the machine of each layer trained on the configurations the layer below generates, or, in one of the sources, on the same data used as input for the renormalization group.

```quote
The networks are trained on the same data used as input for the RG considered above.
Training is through $10000$ steps of contrastive divergence [28].
```

## Remarks

- The number of steps is a number of one experiment, not of the condition: [[koch2020deep]] trains with $10000$ steps, [[iso2018scale]] repeats the renewal procedure for $5000$ epochs, and [[koch2020short]] trains with $30000$ steps at learning rate $10^{-3}$ and batches of $1000$ samples.
- The simplest version of the procedure is CD1, one step of sampling; [[iso2018scale]] adopts it (Section 2.3).
- How a stack is trained across its layers is not part of the condition: [[koch2020short]] trains its stack in a greedy layer-wise manner, each layer on the hidden configurations the layer below generates (Section II.2), while [[koch2020deep]] trains the stacks of its correlator study on the same data used as input for the renormalization group (Section IV-A).
- The condition says nothing about the architecture or the data; a statement that trains by contrastive divergence holds whatever network and whatever samples it is given.