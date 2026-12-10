---
type: phenomenon
summary: "A model that predicts well by exploiting a feature that correlates with the label in training but is not the intended one fails when that correlation breaks, a failure that i.i.d. test data cannot detect."
home:
  - "[[Generalization]]"
  - "[[Phenomena]]"
prerequisites: []
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> A model trained on data with a spurious correlation can reach high accuracy on i.i.d. test data while relying on the spurious feature, and fails when the correlation breaks.

**Shortcut learning** is the reliance of a model on a feature that helps it perform well on training data but is not the feature that a human would consider to determine the label, and that fails when the distribution shifts. The name gathers a family of failures that had been reported separately in vision and language — a network that classifies by texture rather than shape, a model that takes the background of an image as important as the object, a language model that detects a "not" in a natural language argument rather than its content — under one mechanism: the training data contained a feature that was correlated with the label for reasons that do not hold beyond it, and the model learned it because, in the source's words, DNNs "always learn the easiest possible solution to a problem" — which solutions are easy being left, by the source, to four components: architecture, training data, loss function and optimisation. Geirhos et al. give the term its taxonomy and the examples its reputation; Hermann et al. separate the two properties of a feature that decide whether it becomes a shortcut — how reliably it indicates the label, its *predictivity*, and how easily the model can extract it, its *availability*; and Arjovsky et al. make invariance across environments the criterion that separates the two. The phenomenon matters because it shows that a model can be simultaneously an excellent predictor of a held-out set drawn from the same distribution and a poor one of the world it was trained in: the failure is invisible to the standard test.

## The phenomenon

The experiment that gave the literature its name is a synthetic one — Geirhos et al.'s toy example: two shapes, a star and a moon, placed so that the star is always in the top-right and bottom-left quarters of the image and the moon in the top-left and bottom-right quarters. A fully connected network trained on this data learns to classify by the location of the object — a feature that is a perfect [[Shortcut feature (definition)|shortcut]] in the training distribution — reaches 100% accuracy on the training set and 51.0% on a test set where the location is randomised, while a convolutional network of the same data, which cannot see location by construction, reaches 100% on both.

![[A fully connected network on stars and moons classifies by location and fails when location is randomised]]

The same pattern appears in natural data and in natural language, and in each case the shortcut is a feature that is easier to extract than the intended one: texture where a human sees shape, the background of an image where a human sees the object — a cow at a beach is misclassified — and a cue word such as "not" that lets a language model draw a conclusion above chance without understanding the content of a sentence. What makes the failure a phenomenon rather than an accident is that the training set cannot tell the two rules apart: both solve the i.i.d. test set. Geirhos et al. attribute the choice between the rules to four components of a machine learning algorithm — architecture, training data, loss function and optimisation — which together determine the inductive bias and so whether a shortcut is learned; the wiki has no result that states which of the four decides in a given case.

The generative framework of Hermann et al. makes the two candidate properties of a feature explicit. [[Predictivity of a feature (definition)|Predictivity]] is how reliably the feature indicates the label; [[Availability of a feature (definition)|availability]] is how easily the model can extract it. In a controlled synthetic dataset with two features whose predictivities and availabilities are varied independently, a trained multilayer perceptron prefers the more available feature even when it is the less predictive one, and the preference grows with the depth of the model and with the nonlinearity of its activations.

![[A deeper and more nonlinear network over-relies on the more available feature]]

On synthetic images and on naturalistic datasets the same direction appears: a ResNet-18 trained on synthetic images of a circle and a square prefers the object with the larger pixel footprint even when the larger object is the less predictive one, and models trained on Waterbirds and CelebA rely on the background and on the smile more than a Bayes-optimal classifier would, given the same predictivities.

![[ResNet-18 prefers the object with the larger pixel footprint]]

## The smallest model that shows it

The simplest model on the page that shows the phenomenon is the fully connected network on stars and moons: three layers, 1024 units each, trained on a synthetic dataset built so that location is a perfect shortcut. It reaches chance accuracy on the randomised test set, and the same network fits the training set perfectly, so the failure is not a matter of capacity but of what the data makes easy — a reading of the example that the source's four-component account of inductive bias supports but does not state. Geirhos et al. present it as an example rather than as a minimal model; nothing in the source claims it is the smallest network that can show the phenomenon.

![[A fully connected network on stars and moons classifies by location and fails when location is randomised]]

The smallest *explanation* on the page is the two-layer ReLU network in the kernel limit of Hermann et al.: a linear network has no availability bias at all — the sensitivity of its predictor to the amplification of the two features never distinguishes them — while a one-hidden-layer ReLU network does, from the ninth derivative on, with the sign that favours the more available feature. Hermann et al. choose this setting for tractability of the analysis — a two-layer architecture whose ReLU kernel has a closed form — and do not claim no smaller explanation exists.

![[A linear network is unbiased to feature availability]]

![[A one-hidden-layer ReLU network is biased toward the more available feature]]

## Explanations

Three explanations are on the page, each with the model in which it has been shown.

**Availability.** The most direct account is Hermann et al.'s: a feature that is easy to extract — large amplification, shallow nesting, a large pixel footprint — is preferred by the optimiser even when it is less predictive. The source states the preference empirically — models prefer the more-available feature with the architecture held fixed, and the preference grows with depth and with nonlinear activations — and gives one account of why: the wide-network-limit (kernel) sensitivity analysis of its theorems. The account is empirical in its generative framework and proved in its kernel limit: [[A linear network is unbiased to feature availability]] and [[A one-hidden-layer ReLU network is biased toward the more available feature]] are theorems about the [[Neural tangent kernel regression predictor (definition)|neural tangent kernel regression predictor]] of the wide-network limit, under the conditions of [[A wide ReLU network in the kernel regime with a small feature covariance]] and [[Two Gaussian mixture features with independent amplification]].

**Invariance.** Arjovsky et al. give the explanation that turns the phenomenon into a criterion. A shortcut is a correlation that varies across environments: the colour of an image's background, a cow that is seen on grass in one environment and on a beach in another. A model trained by empirical risk minimization on pooled environments absorbs the varying correlation and fails on a new one, because the correlation was never a property of the world. Their remedy is to seek the [[Invariant predictor (definition)|invariant predictor]]: a representation on which one classifier is optimal in every environment. [[A representation invariant across enough training environments is invariant across all environments]] is the theorem that makes the remedy work under linear general position, and [[Invariant risk minimization fixes the Colored MNIST shortcut]] is its demonstration on a shortcut that is spurious by construction.

**The architecture's invariances.** The third explanation is the one the stars-and-moons example makes visible: a convolutional network cannot take the location shortcut because a local filter with a global pooling is invariant to location by design. The shortcut is not only a property of the data but of the space of rules the architecture can express, and the inductive bias of the architecture decides which shortcut is available to be found. This explanation is a reading of the examples rather than a theorem, and the wiki has no result that states it.

What would tell them apart: an experiment that varies availability and invariance independently in one dataset — a shortcut that is easy to extract but stable across environments, and one that is hard but unstable — and measures which of the two predictions the model follows. Hermann et al. vary availability with fixed environments; Arjovsky et al. vary environments with fixed features; neither varies both. Nor does any source on the page combine the two: Hermann et al.'s theorems treat predictivity and availability as separate axes of the same model — the sign of equation (7) favours the more available feature when its predictivity is at least as high, and the source's Figure 5 plots the regions where predictivity wins instead — but do not vary a stability across environments, and Arjovsky et al. do not vary availability.

## How robust is it?

The phenomenon is robust across the architectures and the data of the three sources: fully connected and convolutional networks on synthetic shapes, multilayer perceptrons and ResNets on synthetic two-feature data, ResNet-18 on Waterbirds and CelebA, multilayer perceptrons on Colored MNIST. It survives a change of objective — on Colored MNIST, empirical risk minimization fails on the reversed test environment while the invariance objective of Arjovsky et al. fixes it, though the source does not name the loss the Colored MNIST experiment uses. It survives a change of measure: the [[Shortcut bias (definition)]] of Hermann et al., the test accuracy of Geirhos et al. and the environment-wise accuracy of Arjovsky et al. are different quantities, and each shows the phenomenon.

The remedy is robust only in the settings its sources test. Invariant risk minimization is proved only under linearity, centred noise and linear general position, and the number of training environments it needs scales with the dimension of the representation; the Colored MNIST result is empirical, with two training environments and one reversed test environment. Reducing availability — enlarging the bird of Waterbirds, which shrinks the background, or filtering the background's colour — moves the model toward the core feature, but the source does not report how much availability reduction is needed to remove the bias entirely, and its naturalistic experiments cover two architectures: a ResNet-18 trained from scratch and an ImageNet-pretrained ResNet-50 with a trained readout. The stars-and-moons example shows that an architecture can be built so that a particular shortcut is unavailable; it does not show that every shortcut can be built away.

## What is not understood

What availability *is* remains open. Hermann et al. hypothesize it and manipulate it — amplification and nesting in their framework, pixel footprint in their images — but a hypothesis about what makes a feature available in natural data is not a measurement of it, and the source's own account is that the two factors are the ones it could control. There is no general theory of which features a network will find easy: the theorems of the page are about a two-layer network in the kernel limit with a quadratic approximation of the ReLU kernel, and the trained networks of the experiments are deeper and trained by gradient descent, which the theorems do not cover.

What decides between the rules the data cannot tell apart is also open. The inductive bias of the architecture and the optimiser selects among the rules that fit the training set, but the wiki has no result that predicts which rule a given architecture and optimiser will select on a given dataset. Hermann et al.'s theorems describe the direction of the bias — the sign of the preference for the more available feature — in a kernel limit with a quadratic approximation of the ReLU kernel, not the selection of one rule over another in a trained network; and the explanation by availability is a family of controlled demonstrations rather than a law. Whether the phenomenon has a single cause — whether availability, invariance and architectural invariance are three views of one mechanism or three mechanisms — is not settled by any source on the page.

The distribution shift that makes a shortcut a shortcut is itself a topic of this wiki, and it is planned but not yet written; the pages on what is known about generalization under shift will connect the phenomenon to the results on the shift itself.

## Sources

- [[geirhos2020shortcut]] — the taxonomy, the stars-and-moons example and the survey of shortcuts in vision and language.
- [[herrmann2024foundations]] — predictivity, availability and shortcut bias; the generative framework; the linear and ReLU theorems.
- [[arjovsky2019invariant]] — the invariant predictor, Theorem 9 and the Colored MNIST experiment.