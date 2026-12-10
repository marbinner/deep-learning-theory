---
type: concept
summary: "The first epochs decide much of the outcome: critical periods, rapid kernel change and the onset of linear mode connectivity."
home: "[[Training dynamics]]"
prerequisites: ["[[Deep linear network]]"]
frameworks: []
models: ["[[Deep linear network]]", "[[Matrix factorization]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> In deep networks the first epochs decide much of the outcome: a deficit applied to the data or to a pathway during the early window of training leaves a lasting mark on the learned representation, while the same deficit applied later leaves the outcome unchanged, and in a deep linear network the features that the early epochs learn decide which pathway learns which feature for the rest of training.

**Early phase of training** is the part of a training run in which the learned representation is still being decided: the weights move fast, the directions of the input that the network uses are being chosen, and what the network settles on in this phase constrains what it can reach later. The name gathers the observations that the outcome of a run depends strongly on *when* a change happens rather than only on *what* it is: [[achille2017critical]] find a critical period in image classifiers, a window of the first few dozen epochs during which a blur deficit permanently impairs the final accuracy and outside which it does not; [[kleinman2024critical]] find the same early-only sensitivity in a deep linear network, where a gating deficit to one pathway early in training decides that the other pathway learns every feature. The subject sits between the optimization of the weights and the representation they build: it asks not whether the loss falls, but what the run has settled on by the time the loss has largely fallen.

## Intuition

A training run starts with random weights, and the first updates move them in the directions in which the loss is steepest. Those directions are the ones the data asks for most, so the early epochs select the directions of the input that the network will use, and the later epochs refine the weights within the directions that have been chosen. Once a direction has been used enough, its weights have grown and the gradient in that direction has shrunk, so the run has less reason to explore other directions: the choice made early is hard to undo.

The two sources show the same mechanism from two sides. In the image classifiers of [[achille2017critical]], a blur deficit destroys the small-scale details of the images; a network that meets the blur early builds its features on what it can see, and when the blur is removed the features it has built still explain the clean images poorly, so the accuracy stays impaired. A network that meets the clean images first has already built features that use the small-scale details, and the later blur does not undo them. In the deep linear network of [[kleinman2024critical]], the two pathways compete for the output: the pathway that is ahead on a feature takes it, and the other is left with what remains. A deficit to one pathway early freezes it while it is still near its initialization, so the other pathway takes every feature; a deficit late freezes it after the features are already split, so nothing changes.

Why is the early window special rather than the whole run? Because the learning rates and the gradients are largest at the start: the weights move fastest when they are smallest, and the directions that the loss favours are chosen while the run is still plastic. [[achille2017critical]] track this plasticity with the trace of the Fisher information matrix of the weights, which rises rapidly and then falls while the test accuracy keeps improving (Section 3 of the source); the fall is what ends the critical period.

## The smallest model that shows it

A [[Deep linear network (definition)|deep linear network]] with two parallel pathways is enough: no activation is needed for the early window to decide the outcome. Each pathway is a product of weight matrices, and the output is the sum of the two products, so the network computes a linear map whose training loss is not convex in the weights. With whitened inputs and targets that are a linear map of the inputs, the loss is minimized when the composite of the network equals the input-output correlation matrix of the data, and the continuous-time limit of the update gives one scalar equation per singular value per pathway (Eqs. (5) to (8) of [[kleinman2024critical]]). A gating deficit to one pathway freezes its equations; whether the frozen pathway keeps its features depends only on whether the window falls before or after the modes have grown, which is the whole of the critical period in this model.

![[Early epochs decide the learned features in a deep linear network]]

The model is a natural starting point because the competition between the pathways is exact: the equations can be integrated, and the split of each feature between the pathways can be read off the flow fields (Figure 1 of the source). The effect grows with the depth of the pathways, as the exponent on the scale of the intermediate matrices in the equations does.

## Formal statement

The first statement is the critical period in an image classifier: an early blur deficit permanently impairs the final accuracy, and a deficit removed within the first 40 to 60 epochs does not.

![[Early deficits in CIFAR-10 training permanently impair deep networks]]

The second and third statements are the same effect in a deep linear network, from the two sides: the early deficit decides the split of the features, and the late deficit leaves it unchanged.

![[Early epochs decide the learned features in a deep linear network]]

![[A deficit applied late in training leaves the outcome unchanged]]

The three statements answer different questions. The first says that the effect is real in a trained classifier; the second says what the effect is in a model whose dynamics can be written down; the third says that the sensitivity is to the early window and not to the deficit itself. None is a theorem about a deep nonlinear network: the first is an experiment, and the second and third are exact in the continuous-time limit of a linear model and numerical on its finite-sample runs.

## Evidence and limits

The evidence that the effect is real is empirical, and the source of the classifier result is careful about what it is not. [[achille2017critical]] report the critical period on CIFAR-10 with an All-CNN, and check that it is not an artifact of one architecture or optimizer: it appears on MNIST with a fully connected network and on CIFAR-10 with a ResNet-18, with a constant learning rate and with Adam, and it grows with the depth of the convolutional network (Figures 2 and 3). They also separate the low-level deficits that leave a critical period from the high-level ones that do not: a vertical flip of the images and a permutation of the output labels leave no lasting effect, because the network remains plastic enough to adapt to them (Section 2).

The limits are the limits of the evidence. The classifier result is a set of runs, not a theorem: the numbers it reports are the final test accuracies of the runs it shows, and the account it offers — that the critical period is the time during which the network is plastic, tracked by the Fisher information — is an interpretation of those traces, not a proved account of the deficit experiments. The linear-model results are exact in the continuous-time limit on the infinite-sample loss and numerical on the finite-sample runs; the source proves no theorem about the discrete-time runs with a deficit. The comparison with biological critical periods is qualitative: the authors present the similarity as suggestive, and their networks have no biochemical plasticity to modulate.

## Relation to other ideas

- **Feature learning.** The early phase is when the features are chosen, so it is the part of the run that [[Feature learning|feature learning]] is most about: the directions of the input that the network uses are set while the run is still plastic, and the later epochs refine within them.
- **The lazy and rich regimes.** In the lazy regime the weights barely move, so no early window can decide much; the critical period is a rich-regime phenomenon, where the first updates move the representation itself. See [[Lazy and rich regimes]].
- **Kernel alignment.** The early phase is also when the [[Neural tangent kernel (definition)|neural tangent kernel]] turns towards the target; the alignment of the kernel is one measurable version of the representation being decided, and the two subjects meet on the same epochs. See [[Kernel alignment during training]].
- **Early stability to noise.** The early phase is also when the network becomes stable to the noise of [[Stochastic gradient descent (definition)|stochastic gradient descent]]: the same epochs that decide the representation are the epochs in which the network's response to perturbation settles. See [[Networks become stable to SGD noise early in training]].
- **Catastrophic forgetting.** The critical period is the mirror of [[Catastrophic forgetting]]: a deficit early in training is remembered, because the representation is built around it, while a deficit late is forgotten, because the representation is already built.