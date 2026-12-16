---
type: definition
kind: object
summary: A delayed working-memory task in which a recurrent network sees two random-process stimuli in sequence and outputs their summation class after delays.
axis: [data, target]
source: "[[ghazizadeh2021slow]]"
locator: "Section 0.11, Working memory task details"
review: draft
---

A **sequential pattern-matching task** is a trial-based working-memory task for a recurrent network. Each trial presents two two-dimensional Gaussian-process stimuli drawn from the latent space of a variational autoencoder trained on MNIST digits, separated by delay intervals and followed by a response interval; the association to learn is a summation-like rule with three possible outcomes from two stimuli. During the delay periods, optimization encourages a constant linearly decoded latent representation of the stimulus, and during the response interval it encourages the corresponding output ([[ghazizadeh2021slow]], Section 0.1).

```quote
In this study, we considered a sequential pattern-matching task that takes into account key aspects of working memory tasks: stimulus processing, memory encoding and response execution [20]. Our goal was to use a task of sufficiently low dimension as to be able to perform tractable and potentially illuminating post-hoc analysis on the emergent dynamics of RNNs. In the proposed task, each trial consists of two random process stimuli that are sequentially presented and interleaved with delay intervals, followed by a brief response interval (Fig. 1). Each stimulus is a two-dimensional Gaussian process obtained in the latent space of a Variational Auto Encoder (VAE) trained on the MNIST dataset of hand-written digits. We designed the task pattern association rule to emulate summation, which differs from simple match or non-match tasks [40]. Specifically, to keep the dimensionality of the task low, we use two different stimuli resulting in 3 potential task outcomes (for summation).
```

## Remarks

- The task is called sequential pattern matching by the source; its trials contain two delay periods and a response interval ([[ghazizadeh2021slow]], Section 0.1, Figure 1a).
- The source uses stimuli from digits 1 and 0, and encodes the three summation outcomes as 0.5, 1 and 1.5 (Section 0.16).
