---
type: paper
title: "Continual Learning Through Synaptic Intelligence"
authors: [Friedemann Zenke, Ben Poole, Surya Ganguli]
year: 2017
venue: "International Conference on Machine Learning (ICML) 2017"
arxiv: "1703.04200"
summary: "Introduces synaptic intelligence, an online per-synapse importance measure; penalising its changes reduces catastrophic forgetting: the earliest-task degradation becomes minor, and on split CIFAR-10 consolidation performs better."
review: draft
---

## What it shows

- A synapse endowed with a three-dimensional state — its current value, its past value, and an online estimate of its importance toward past tasks — largely alleviates catastrophic forgetting where a scalar synapse suffers it (Section 1); the abstract says the framework "dramatically reduces catastrophic forgetting" on sequences of related classification problems.
- The importance measure $\omega_k$ is the path integral of the gradient against the parameter update, computable locally during training at no extra gradient cost (Equations 2 and 3); the consolidation penalty is a squared penalty on parameter changes weighted by the accumulated importance normalized by the squared movement of the parameter (Equations 4 and 5).

- On split MNIST with a two-hidden-layer MLP and a multi-head readout, without consolidation the average accuracy on the first tasks falls back to chance level after all five tasks, while with consolidation the degradation is minor (Section 5.1, Figure 2).
- On permuted MNIST with a two-hidden-layer MLP, the network without consolidation learns the most recent task and rapidly forgets previous ones, while with consolidation it retains high accuracy on the first task while learning nine further tasks, performing only slightly worse than a network trained on all the data simultaneously, and comparably to elastic weight consolidation (Section 5.2, Figure 3).
- On split CIFAR-10 with a convolutional network, consolidation performs significantly better than the control on both tasks, with a small but significant improvement (about 4.5%) in validation accuracy on the second task that the authors read as improved transfer (Section 5.3, Figure 4).
- For a quadratic error function under batch gradient descent, the time-integrated quantity that the importance measure computes averages over initial conditions to one half times the Hessian, and equals the diagonal Hessian up to a scale factor when the Hessian is diagonal or rank one (Section 4, Equations 10-14); at high signal-to-noise ratio in the gradient estimate the authors expect the stochastic-gradient results to hold to good approximation.

## Limits

The theory is for a quadratic error function and batch gradient descent, and extends to stochastic gradients only as an expectation at high signal-to-noise ratio. The consolidation strength is a hyperparameter tuned per benchmark. The permuted-MNIST result keeps the state of the Adam optimizer between tasks, and the split-MNIST and split-CIFAR-10 results use a multi-head readout, which the paper notes avoids crosstalk at the readout layer. The paper does not test reinforcement-learning settings.

> [!notation]
> - $\omega_k$ — the importance of parameter $k$ toward the tasks trained so far: the running sum of the product of its gradient with its parameter update.
