---
type: definition
kind: quantity
summary: The number of times a training example goes from correctly classified to misclassified between consecutive SGD updates, counted at its presentations in the minibatches of one training run.
source: "[[toneva2019empirical]]"
locator: "Section 3.1, Algorithm 1"
review: draft
---

The **forgetting count** $F_i$ of a training example $i$ is the number of [[Forgetting event|forgetting events]] it undergoes during one training run: each time the example is drawn in a minibatch and the network, which classified it correctly at its previous presentation, misclassifies it at the current one, the count rises by one. Examples that are never correctly classified count as forgotten an infinite number of times for sorting. The source computes the count only at the presentations of the example, which gives a lower bound on the number of flips during training.

```quote
In practice, for each example, we subsample the full sequence of forgetting events by computing forgetting statistics only when the example is included in the current mini-batch; that is, we compute forgetting across presentations of the same example in subsequent mini-batches. [...] Samples that are never learnt are considered forgotten an infinite number of times for sorting purposes.
```

> [!notation]
> - $F_i$ — the forgetting count of training example $i$.

## Remarks

- The count is a property of one training run of one network on one dataset, not of the example alone: the source measures it across five to one hundred random seeds, and across architectures in the transfer experiments of Section 6.
- The source sorts examples by this count and uses the sorted order to remove examples from the training set ([[Removing the least forgotten examples costs little test error]]); the sorted order is what the page [[Example difficulty]] is about.
- The source writes the count as `T[i]` in its Algorithm 1; this note gives it the symbol $F_i$.
