---
type: phenomenon
summary: "A temporary deficit in the training data, labels or a pathway of a network during early training leaves a lasting impairment after the deficit is removed, in image classifiers and in deep linear networks."
home: "[[Phenomena]]"
prerequisites: ["[[Early phase of training]]", "[[Deep linear network]]"]
frameworks: []
models: ["[[Deep linear network]]", "[[Matrix factorization]]"]
architectures: ["[[Convolutional networks]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> A temporary blur deficit to the images, or a gating deficit to a pathway of the network, during early training leaves a lasting mark on what the network learns, while the same deficit applied late in training has little or no effect, as reported in image classifiers ([[achille2017critical]]) and in deep linear networks ([[kleinman2024critical]]); high-level deficits such as a vertical flip or a label permutation leave no lasting effect ([[achille2017critical]]).

**Critical learning periods** are windows early in training during which a temporary blur deficit to the inputs or a gating deficit to a pathway of a network changes the learned representation in a way that persists after the deficit is removed. [[achille2017critical]] report such windows in convolutional networks trained for image classification: a blur deficit over the first 40 to 60 epochs permanently lowers the final accuracy, whereas high-level deficits such as a vertical flip of the images or a permutation of the output labels leave no lasting effect. [[kleinman2024critical]] report the same early-only sensitivity in deep linear networks: an early gating deficit to one pathway makes the other pathway learn every feature, while a late deficit leaves the learned split unchanged. The phenomenon places the initial transient of training among the things a theory of learning has to account for, alongside the asymptotic solution that training reaches.

## The phenomenon

The finding has been reported in two kinds of setting: image classification with convolutional networks ([[achille2017critical]]) and deep linear networks whose training dynamics can be written down ([[kleinman2024critical]]). The statements below collect the observations and derivations on which the page rests.

![[Early deficits in CIFAR-10 training permanently impair deep networks]]

![[High-level deficits leave no lasting effect in image classifiers]]

![[Early epochs decide the learned features in a deep linear network]]

![[A deficit applied late in training leaves the outcome unchanged]]

![[Pre-training on a higher-rank matrix completion task impairs generalization]]

In the image classifiers of [[achille2017critical]], the two sides of the window separate a blur deficit, which destroys small-scale details of the images and permanently impairs the final accuracy unless it is removed within the first 40 to 60 epochs, from high-level deficits, a vertical flip of the images and a permutation of the labels, which leave the test accuracy largely flat and from which the network recovers its baseline accuracy. In the deep multi-pathway linear model of [[kleinman2024critical]], the same deficit applied during the first epochs makes every feature be learned by the other pathway, while a deficit applied after the features have been learned leaves the split unchanged and a deficit in the middle of training affects only the modes not yet learned. In the matrix-completion setting of the same paper, a sufficiently long pre-training on a higher-rank task impairs generalization to a lower-rank task, more strongly for deeper factorizations and in the low-sample regime (Section 4.2 and Figures 4 and 5 of [[kleinman2024critical]]).

## The smallest model that shows it

An activation function is not needed. In the [[Deep multi-pathway linear network|deep multi-pathway linear network]] of [[kleinman2024critical]], two linear pathways in parallel sum their outputs, and with [[Whitened inputs|whitened inputs]], targets that are a [[Targets are a linear map of the inputs|linear map of the inputs]], and all weight matrices diagonal at initialization, the continuous-time limit of gradient descent gives one scalar equation per singular mode of the input-output correlation matrix and per pathway (Eqs. (5) to (8) of [[kleinman2024critical]]). The modes grow one after another in order of their magnitude, and the two pathways compete for each mode. A gating deficit removes the gradient from one pathway over a window. If the window falls before a mode has grown, the other pathway takes that mode; if every mode has already grown, removing the gradient changes nothing that remains to be learned, which is why only the early window matters. The same paper reports the same early-only sensitivity in simulations of nonlinear networks with tanh and ReLU activations (Figures 11 and 12 of the source).

## Explanations

The two sources explain the early window in their own settings and by different mechanisms. In image classifiers, [[achille2017critical]] measure a quantity that changes over training and tracks the deficit sensitivity: the trace of the Fisher information matrix of the weights, which they use to measure the effective connectivity of the network (Section 3 of the source).

![[The trace of the Fisher information rises and then falls during image-classifier training]]

[[achille2017critical]] describe the early phase of training as a memorization phase in which the network acquires information about the data and the trace of the Fisher information grows, followed by a reorganization or forgetting phase in which the trace falls while test accuracy keeps improving (Section 3). They interpret the sensitivity to a blur deficit as a loss of "Information Plasticity": a layer-wise analysis on an All-CNN shows that an early blur deficit shifts the weight of the Fisher information to the higher layers, and that the layers can partially redistribute their connection strength if the deficit is removed early but remain substantially fixed if it is removed after the consolidation phase (Figure 5 of the source). They also interpret the period geometrically as the crossing of high-curvature bottlenecks: once the network has entered a low-curvature valley, a change in the data statistics leaves it there (Section 3 and Section 4 of [[achille2017critical]]). These readings are interpretations of the traces, not theorems about the deficit experiments.

In the deep linear models, [[kleinman2024critical]] explain the effect by competition between pathways for each singular mode: from a small initialization the modes grow along sigmoidal trajectories in order of their magnitude, and an early gating deficit freezes one pathway before the modes have grown, so the other pathway takes them (Sections 3.1 to 3.3 and Figures 1 and 2 of the source). The same paper derives the stronger effect at greater depth from the depth that enters the scalar mode equations as an exponent: in the multi-pathway model the exponent is the depth of the pathway (Eqs. (7) and (8)), and in matrix completion the singular values obey a differential equation whose exponent depends on the depth of the factorization (Eq. (10)); deeper factorizations make larger singular values grow faster and smaller ones slower (Sections 3.1, 4.2, and Appendix B of the source).

## How robust is it?

The image-classifier result is not confined to one architecture, optimizer or dataset. [[achille2017critical]] report the blur critical period on CIFAR-10 with an All-CNN and with a ResNet-18, on MNIST with a fully connected network, with a constant learning rate and with Adam, and report that the effect grows with the depth of the convolutional network (Figures 2 and 3 of the source). Increasing the weight decay makes the critical period longer and less sharp, until training stops working properly (Figure 3, bottom left). High-level deficits do not induce the period, and a white-noise deficit produces a less severe impairment than the blur deficit (Section 2 and Figure 2).

In deep linear networks the effect is also not tied to one depth or one task. [[kleinman2024critical]] report it in the two-pathway model with the effect becoming more pronounced as the depth grows (Figures 1 and 2), in nonlinear simulations with tanh and ReLU activations (Figures 11 and 12), and in matrix completion, where depth-one factorizations are unaffected and deeper factorizations are increasingly impaired, and where the effect is most prevalent in the low-sample regime and not observed with 3000 or 4000 observations (Section 4.2 and Figures 4 and 5 of the source). In the matrix-completion experiments the effect is reported when the pre-training task has higher rank than the final task but not in the reverse direction (Section 4.2 of the source).

## What is not understood

Neither source gives a theorem that derives the critical period of a nonlinear network from its training dynamics. The image-classifier results of [[achille2017critical]] are empirical observations of test accuracy and of the Fisher information trace over the runs shown, and the paper states no theorem; the readings in terms of Information Plasticity and bottleneck crossings are its interpretations of those traces (Section 3 and Section 4 of the source). The exact analysis of [[kleinman2024critical]] is for deep linear networks and continuous-time limits, and the behaviour of nonlinear networks is reported from simulations (Figures 11 and 12 of the source). [[kleinman2024critical]] cite [[achille2017critical]] as related empirical evidence (Section 2 and Section 4.2 of [[kleinman2024critical]]), and state that why critical periods emerge in deep networks is still an open question, in particular whether they depend on particular architectural or optimization details (Abstract of [[kleinman2024critical]]).
