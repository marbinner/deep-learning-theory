---
type: result
summary: On CIFAR-10 and CIFAR-100, GraNd and an uncertainty score give a lower test accuracy than a random subset of the same size below a compression level of about 0.3; DeepFool is close to random when the subset is chosen at epoch 1.
rigor: empirical
provenance: published
source: "[[ayed2023data]]"
locator: "Section 5.3 and Figure 11"
assumes: ["[[CIFAR-10]]", "[[CIFAR-100]]", "[[Stochastic gradient descent (definition)]]"]
unreported: ["initialization", "objective"]
about: ["[[Data pruning and scaling laws]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

On [[CIFAR-10]] with a ResNet-18 and on [[CIFAR-100]] with a ResNet-34, among three [[Score-based pruning algorithm|score-based pruning algorithms]], GraNd and an uncertainty score give a lower test accuracy than a uniformly random subset of the same size when the compression level is below about 0.3. DeepFool does too, except when the subset is selected at epoch 1, where the source reports it as close to random pruning. The selection of the subset was made at epoch 1 or epoch 5 of a probe run, and the final model was trained on the selected subset.

```quote
As expected, we observe a consistent decline in the performance of the trained model when the compression ratio $r$ is small, typically in the region $r<0.3$. More importantly, we observe that SBPA methods (GraNd, DeepFool, Uncertaintyin orange) perform consistently worse than Random pruning (in green), confirming our hypothesis.
```

## Method

- **Data and networks.** CIFAR-10 with ResNet-18 and CIFAR-100 with ResNet-34.
- **Scores.** GraNd (the expected squared norm of the per-example gradient at initialization), DeepFool (the perturbation needed to change the predicted class), and the entropy of the predicted class probabilities. The subsets were selected at epoch 1 and at epoch 5 of a probe run.
- **Training.** Stochastic gradient descent with a decaying learning rate chosen by a grid search, following the setup of the earlier study that the source compares with. The final model was trained from scratch on the selected subset.
- **What is compared.** Test accuracy against the compression level for each score and for a uniformly random subset, at each selection epoch, with confidence intervals over three runs.

## Remarks

- The comparison is at the same number of examples, so it is a statement about the quality of the retained subset and not about the cost of training.
- The source reports that a calibration protocol that reserves part of the budget for random examples raises these scores above random pruning for some choices of its parameter, so the failure is a property of the uncalibrated score-based algorithm.
- The selection epoch matters: the source says DeepFool is close to random pruning when the subset is selected at epoch 1.
