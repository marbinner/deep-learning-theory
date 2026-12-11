---
type: result
summary: "Across 128 reinforcement learning agents, weight norm, feature rank, dead units and weight rank each correlate with plasticity loss with both signs, so none of them explains it."
rigor: empirical
provenance: published
source: "[[lyle2023understanding]]"
locator: "Section 5.2, Figure 3"
assumes: ["[[MNIST]]", "[[CIFAR-10]]"]
unreported: ["algorithm", "initialization"]
about: ["[[Loss of plasticity]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
review: draft
---

Across 128 DQN agents trained on classification problems whose observations are images from [[MNIST]] or [[CIFAR-10]], with two network architectures, and probed every 5000 steps for their ability to fit new random targets, each of four quantities — the norm of the weights, the rank of the features, the number of dead units and the rank of the weight matrices — correlates with plasticity positively in some problems and negatively in others, and in many problems not at all. No one of them is therefore a causal explanation of the loss of plasticity.

```quote
In Figure 3, we show scatterplots illustrating the relationship between plasticity and each statistic, where each point in the scatterplot corresponds to a single training run. We see that for each of four quantities, there exists a learning problem where the quantity positively correlates with plasticity, and one in which it exhibits a negative correlation. In many learning problems the correlation between plasticity loss and the quantity of interest is nonexistent.
```

## Method

Each agent is a DQN agent trained on one of three classification MDPs whose observation space is MNIST or CIFAR-10: a true-label task, in which the reward is one when the action matches the state; a random-label task, in which each image is given a random label; and a sparse-reward task. The two architectures are a fully connected network with two hidden layers and a convolutional network with two convolutional and two fully connected layers. Plasticity is measured as in [[Plasticity]]: the network is copied every 5000 steps, its optimizer is run for 2000 steps on each of 10 new random regression targets, and the final loss is compared with the loss of a baseline predictor. The probe loss is the squared difference between the network's prediction and a random regression target, built by applying a high-frequency sine to the output of a randomly initialized network of the same architecture and shifting it by an offset equal to the network's mean prediction (Eq. (4) and Section 3.1); the temporal-difference error of Eq. (1) is the agent's primary objective, not the loss that the probe optimizes. The four statistics are logged at the same steps. The paper reports the optimizers as varying across the runs without naming them.

## Remarks

- The argument is a falsification one: for a quantity to explain the loss, its correlation with plasticity should keep its sign across interventions, and the paper exhibits a problem of each sign for every quantity (Section 5.2).
- The paper's positive proposal is that the loss of plasticity follows the curvature of the loss landscape, which it supports with learning curves and Hessian spectra rather than with a theorem (Sections 4.2 and 5.3).
- This result bears on [[Loss of plasticity]] without saying that the phenomenon occurs or does not occur in its setting, which is why it names the article in `about` and no phenomenon in `shows`.
