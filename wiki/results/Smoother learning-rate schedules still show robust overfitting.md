---
type: result
summary: On CIFAR-10, smoother learning-rate schedules produce smoother robust test curves that still rise late in training, and their best checkpoints are worse than that of the discrete piecewise decay schedule.
rigor: empirical
provenance: published
source: "[[rice2020overfitting]]"
locator: "Section 3.1 and Figure 2"
shows: ["[[Robust overfitting (definition)]]"]
assumes: ["[[CIFAR-10]]", "[[Adversarial training]]", "[[Projected gradient descent adversary]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, regime]
review: draft
---

On [[CIFAR-10]], a pre-activation ResNet18 is trained by [[adversarial training]] against a ten-step [[projected gradient descent adversary]] in an $\ell_\infty$ ball of radius 8/255, under five learning-rate schedules: the source's piecewise decay, which starts at 0.1 and is divided by 10 at epochs 100 and 150, a multiple decay that reduces the learning rate by 0.01 every 50 epochs, a linear decay, a cyclic schedule that rises to 0.2 and falls again, and a cosine decay from 0.1 to 0. The source reports that every schedule other than the piecewise decay gives a smoother curve of robust test error that still shows robust overfitting, and that the best robust test error under each of them is strictly worse than the 46.7% of the piecewise decay schedule; most of them achieve their best checkpoint well before training has converged, while the cyclic schedule's best checkpoint falls near the end of its second phase.

```quote
In summary, we find that smoother learning rate schedules (which take smaller decay steps or interpolate the change in learning rate over epochs) simply result in smoother curves that still exhibit robust overfitting. Furthermore, with each smoother learning rate schedule, the best robust test performance during training is strictly worse than the best robust test performance during training with the discrete piecewise decay schedule.
```

## Method

Each schedule is run on the same architecture, dataset, adversary and training configuration, with only the learning rate as a function of the epoch changed. The piecewise decay starts at 0.1 and is divided by 10 at epochs 100 and 150 over 200 epochs; the multiple decay starts at 0.1 and is reduced by 0.01 every 50 epochs over 500 epochs; the linear decay holds 0.1 for 100 epochs, falls to 0.01 over the next 50, and holds 0.01 for 50; the cyclic schedule rises linearly to 0.2 at two fifths of the 200 epochs and falls back over the rest; the cosine schedule interpolates from 0.1 to 0 over 200 epochs.

## Remarks

- The source reports the best robust test error of the piecewise decay schedule as 46.7% in this comparison, the value it reports elsewhere for the same run.
- The cyclic schedule is an exception in one respect: its best checkpoint falls near the end of its second phase, because the learning rate has already fallen; the source still reports a rise in robust test error within each phase.