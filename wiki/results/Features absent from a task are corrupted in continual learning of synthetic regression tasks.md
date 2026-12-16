---
type: result
summary: "On synthetic regression tasks whose shared linear feature alternates, a four-layer ReLU network's similarity to the feature rises when it is present and falls when it is absent, plateauing near 0.8."
rigor: empirical
provenance: published
source: "[[zhang2022feature]]"
locator: "Section 4.2, Figure 4"
assumes: ["[[Synthetic regression tasks with alternating linear features]]", "[[Stochastic gradient descent with a fixed learning rate and batch size]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [initialization, objective]
about: ["[[Feature erasure versus readout drift]]"]
review: draft
---

On a synthetic task sequence in which two linear shared features $h_1$ and $h_2$ alternate tasks, a four-layer ReLU [[Multilayer perceptron|multilayer perceptron]] of width 100 shows feature forgetting: the cosine similarity between the learned first-layer weights and the ground-truth feature subspace rises while a task containing that feature is learned and falls while a task without it is learned. The top five units' similarity to $h_1$ increases on odd tasks and moves away on even tasks, and plateaus around $0.8$ rather than continuing to improve (Section 4.2, Figure 4). The left panel of the source's Figure 4 averages five runs; the middle feature-similarity panel shows individual first-layer units.

```quote
We train a 4-layer MLP with ReLU on the task sequence and evaluate the representation in Figure 4. The deficiency of continual representation learning is apparent compared to multi-task learning. Looking at the similarity of learned features with the ground-truth feature, we observe that the features are getting closer to ground-truth when learning on a task with the feature present, and are moving away when the feature is absent (getting closer to $h_{1}$ on odd numbers of tasks and moving away on even numbers of tasks). This clearly shows an example of feature forgetting: if a learned feature is temporarily absent in a task, it is likely to be corrupted to some extent by the gradient updates. The similarity graph in Figure 4 shows that during the process of continual learning, the effect of feature forgetting is counteractive to feature learning: it slows down or can even stop features from improving asymptotically — the similarity plateaus at around 0.8 due to feature forgetting.
```

> [!notation]
> - $h_1$, $h_2$ — the two shared linear low-level features that alternate across tasks in the synthetic sequence.

## Method

Empirical. Tasks are sampled from a synthetic regression distribution with inputs on a random low-dimensional linear manifold and a target composed of a shared linear feature and a task-specific kernel interpolation function. The sequence alternates between the two shared features $h_1$ and $h_2$; the network is a four-layer ReLU multilayer perceptron of width 100. After each task, the source measures the cosine similarity between each first-layer unit's weight vector and its projection on the subspace spanned by the ground-truth feature matrix, and plots the top five units for the sequence; the left panel of the figure averages five runs.

## Remarks

- The result is about feature drift in a controlled synthetic regression setting and does not measure recovery of an old output layer from few examples.
- The source reports that the same qualitative pattern appears with other repetition patterns, number of features and nonlinear shared features in Appendix C.2, and proposes gating adapters to reduce feature forgetting in Section 5.
- The source uses the general SGD optimization configuration of Appendix B.5 (SGD with learning rate $0.1$, batch size $16$ and early stopping with a maximum of $20$ epochs) as the baseline for its experiments, while the loss function and initialization for this synthetic experiment are not reported.
