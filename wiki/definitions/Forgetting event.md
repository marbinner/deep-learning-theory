---
type: definition
kind: property
summary: The property of a training example that the network classifies it correctly at one SGD update and incorrectly at the next, the flip that makes an example "forgotten".
source: "[[toneva2019empirical]]"
locator: "Section 3"
review: draft
---

A training example $(x_i, y_i)$ of a classifying network trained by stochastic gradient descent is **forgotten** at step $t$ if the network classifies it correctly at step $t$ and incorrectly at step $t+1$: the accuracy of the example, $\mathbf{1}\{\hat y_i^t = y_i\}$ with $\hat y_i^t$ the label the network predicts at step $t$, falls between two consecutive updates. A **learning event** is the opposite flip, incorrect to correct. The source counts these flips only at the presentations of the example in its minibatches, so the count is a lower bound on the flips during training.

```quote
Example $i$ undergoes a forgetting event when $\text{acc}_{i}^{t}$ decreases between two consecutive updates: $\text{acc}_{i}^{t}>\text{acc}_{i}^{t+1}$. In other words, example $i$ is misclassified at step $t+1$ after having been correctly classified at step $t$. Conversely, a learning event has occurred if $\text{acc}_{i}^{t}<\text{acc}_{i}^{t+1}$.
```

## Remarks

- The source writes the predicted label as `ŷ` and the indicator as `acc` with a superscript for the step; this note writes the prediction $\hat y_i^t$ and spells the indicator out. An example that is never correctly classified undergoes no forgetting event under this definition.
- The definition is binary: it reads only whether the prediction at each presentation is the right one, and says nothing about how far the prediction is from the label. The source measures that separately, by the misclassification margin at the forgetting events ([[The number of forgetting events correlates negatively with the misclassification margin]]).
- The events of one example over a whole run are its [[Forgetting count]], and an example that is learnt at some point and never forgotten after is called *unforgettable* in the source; the property of being unforgettable is the count being zero after the first learning event.
