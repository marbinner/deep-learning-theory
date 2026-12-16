---
type: assumption
summary: "One class of rotated MNIST is missing one pose during training, and that pose is the out-of-distribution test split."
axis: [data, target]
source: "[[perin2024neural]]"
locator: "Section 3"
review: draft
---

For $N$ rotation angles, the rotated-MNIST dataset contains $N$ rotated copies of every MNIST image with angles that are multiples of $2\pi/N$. Pick one digit class as the leave-out class. The training and in-test splits are a random $90/10$ split of the rotated dataset except for the upright samples of the leave-out class; those upright samples form the out-test split. The task is to predict the labels of the out-test samples, which is an out-of-distribution generalization problem toward the missing pose.

```quote
We start by constructing the rotated-MNIST dataset: for all samples in MNIST, we generate $N$ rotated samples, where the rotation angles are multiples of $2\pi/N$.
We choose a digit class, which we refer to as the leave-out class (Fig. 1A).
We define the “training” and the “in-test” splits as a 90/10 random split of the whole rotated MNIST dataset, except the upright samples of the leave-out class.
These samples, instead, constitute what we call the ‘‘out-test’’ split.22

[...]

We report the accuracies of the three models in the case of 8 rotation angles in Fig. 1B.
The in-test accuracy closely tracks the training set accuracy; however, the out-test accuracy is considerably lower for all the considered models. Training for very long times ($>$1000 epochs) did not improve out-test accuracy (no grokking happens).

We find that increasing the number of angles leads to better out-test performance across models (Fig. 1C).
Successful generalization is achieved when the number of angles sampled is sufficiently large.
```

> [!notation]
> - $N$ — the number of rotation angles in an orbit.

## Remarks

- The source calls the out-test split an out-of-distribution task and stresses that it tests whether the network extrapolates the cyclic symmetry observed on the other classes and poses to the missing pose.
- The construction is used by [[Standard classifiers fail to extrapolate a held-out pose of rotated MNIST]].
