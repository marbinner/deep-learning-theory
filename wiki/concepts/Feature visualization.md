---
type: concept
summary: "Synthesizing the inputs that most excite a unit, and what such pictures do and do not show about what the unit computes."
home: "[[Interpretability]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A feature visualization is an input synthesized to excite a unit strongly; it shows what the unit responds to, but not whether what it responds to is what the unit computes, or all of it.

**Feature visualization** is the family of methods that synthesize the inputs that most excite a unit of a trained network — a neuron, a channel, or a whole layer — and read the synthesized pictures as evidence of what the unit looks for. The central procedure is [[Activation maximization|activation maximization]]: with the network frozen, an input is optimized to maximize the activation of the unit, by gradient ascent on the input itself. The formulation the method maximizes was introduced by Erhan, Bengio and others, the DeepDream pictures were made by running it on all the units of a layer at once, and the survey of [[nguyen2019survey]] takes as its reference for the name Olah, Mordvintsev and Schubert's Distill article on the subject. It sits beside [[Attribution methods|attribution]] on the same hub: where attribution studies which part of a given example causes the network to activate, feature visualization generates the example itself. The pictures are evidence a trained network gives about its own units, and they are easy to over-read: what an optimized input shows depends on the objective, on the prior that regularizes it, and on the unit being one of several that share a concept. This page collects what the method is, what its pictures show, and the limits the survey and the papers it reviews state.

## Intuition

A unit of a trained network fires on some inputs and not on others. The inputs it fires on are evidence of what it detects, but a fixed dataset gives that evidence only where the dataset happens to contain such inputs, and a real image that fires a unit mixes the things causing the firing with things that merely accompany them: a unit that fires on a bird on a branch may care about the bird, the branch, or both. Optimization removes both difficulties. It synthesizes an input from scratch, so it can ask questions a fixed dataset cannot answer — how the picture would have to change to fire the unit more, whether the unit fires on a concept the dataset never shows — and, as the Distill article that named the method puts it, it separates the things causing the behaviour from the things that merely correlate with them.

The synthesis is an optimization, and an unconstrained one finds the cheapest way to fire a unit: patterns of high-frequency noise that activate it strongly and occur in no real image. The survey of [[nguyen2019survey]] calls these "rubbish examples" that "look like nothing but that highly activate a given unit", and notes that starting from a real image instead leads to adversarial examples. The fix is a prior: a constraint, hand-designed or learned, that keeps the synthesized input inside the set of images one can interpret. The prior is part of the method, and a strong prior can put into the picture what came from it rather than from the network.

The third difficulty is that a unit may not be the right unit to look at. A neuron can respond to several unrelated concepts at once — the [[Polysemanticity|polysemanticity]] of trained networks; the survey of [[nguyen2019survey]] notes that "a neuron can be multifaceted in that it responds strongly to multiple distinct types of stimuli" — and a single optimized picture shows only one facet of what the unit responds to. The picture is genuine; it is not the whole story.

## The smallest model that shows it

The smallest case is a single unit of a small classifier, optimized from a random image with no prior. The activation rises to high-frequency patterns that the unit classifies as the target class while looking like nothing — the survey's Figure 2, where the "bell pepper" output of CaffeNet is maximized to an image that "has high frequencies and is not human-recognizable" despite highly activating the unit. This failure is what the priors in the literature are built to avoid, and it is the first thing the survey of [[nguyen2019survey]] states: maximizing the activation alone, with no constraint on the image, "often yields uninterpretable images", rubbish examples that highly activate the unit and look like nothing.

The next case adds the prior. With a hand-designed natural-image prior — smoothness, a penalty on extreme pixel intensities, a patch prior — the same optimization produces pictures a human can read, and the survey reviews them in Section 2. A stronger prior, a deep generator network trained to invert the features of an encoder network, produces pictures that look almost real: [[nguyen2016deep]] optimize the latent code of the generator instead of the pixels — in the paper's experiments the encoder is CaffeNet, the network visualized, and the prior is also applied to other networks — and report that the images look almost real, shown side by side with the top-9 real validation images that activate the same unit. Each prior buys interpretability at a price: the survey notes that the generator's images have limited diversity and are qualitatively similar to the real top-9 images that activate the unit, and that with a strong prior "it is unclear whether a synthesized visual feature comes from the image prior or the target network being studied or both".

The smallest case that shows a unit's full range is not a single picture but a family of them. [[nguyen2016multifaceted]] cluster the training images that activate a unit and synthesize a separate picture for each cluster, and report that one class neuron can fire on a movie theater's inside and its facade, on rows of produce and on a storefront — facets that previous activation maximization, which constructs one image without regard for them, mixes together, and that clustering the training images and initializing from each cluster's mean image uncovers.

## Formal statement

The procedure itself is a definition, and the three findings below are what the method's pictures have been measured to show.

![[Activation maximization]]

The first finding is that the axis-aligned basis of a trained convolutional network is part of what its interpretability is: rotate the representation and the detectors go with it, while the discriminative power of the representation does not move.

![[A random rotation of a convolutional layer keeps discriminative power while losing most of its unique detectors]]

The second finding is about the evidence a classifier integrates: hiding parts of an image from it never raises its class score for most images, so the visual evidence is ordered by how much of it is hidden.

![[Visual evidence is integrated monotonically for most ImageNet validation images]]

## Evidence and limits

The evidence for the method is qualitative at its core. The objectives the method can maximize — a neuron, a channel, a whole layer, the class logits before the softmax or the class probabilities after it — are the Distill article's list, which reports from its experience that optimizing pre-softmax logits produces images of better visual quality; the survey of [[nguyen2019survey]] discusses the objective as the raw activation of its Equation 1 against the log-of-softmax of the selectivity objective of its Section 4. The survey reviews the hand-designed and learned priors, a probabilistic reading of the method as sampling from a generative model made of an image prior and the recognition network, and the applications: visualizing output units of new tasks, hidden units, groups of units and training-time feature evolution, synthesizing videos, debugging colour-space bugs, conditioning on sentences and segmentation maps, and reconstructing stimuli for biological neurons. It also lists the open challenges: comparing features across models needs a prior general enough to avoid bias, no rigorous evaluation of activation maximization methods exists, a powerful prior risks attributing to the network what came from the prior itself, and concepts can be distributed beyond single neurons.

The limits are the ones the survey and the papers it reviews state. Unconstrained optimization yields high-frequency patterns — the survey's "rubbish examples" that "look like nothing but that highly activate a given unit" — which it attributes to optimizing in the high-dimensional image space, where pixel-wise changes are slow and uncorrelated and it is easy to raise the activation by adding local discriminative features rather than global structure; starting from a real image instead leads to adversarial examples. Optimization can show only one facet of a feature, so a single picture can mislead even when it is genuine. A strong learned prior produces the most photorealistic visualizations but may leave it unclear whether a synthesized feature comes from the image prior or the target network. And the unit itself may not be the right semantic unit: the survey notes that a neuron can be multifaceted, responding strongly to several distinct types of stimuli, so one optimized picture is one facet and not the whole of what the unit responds to.

The two findings on this page are empirical and narrow. The rotation experiment is on one representation — the conv5 layer of an AlexNet trained on Places205 — and the measure of interpretability is the number of unique detectors against the Broden dataset, which scores a unit only against concepts the dataset contains. The monotonicity measurement is on one classifier, VGG-16, on the ImageNet validation set, and it holds for most images, not all: the source states that the ordering may not always hold.

## Relation to other ideas

Feature visualization sits beside the other methods of [[Interpretability|interpretability]] on the same hub. [[Attribution methods]] attribute an output to inputs or components; the two are distinguished by what each generates — an example, or a map of where an example matters. [[Probing]] asks what can be decoded from a representation; feature visualization asks what input makes a unit fire. [[Sparse autoencoders]] take the complementary approach to the unit problem: where feature visualization optimizes the input of one unit at a time, sparse dictionary learning looks for the directions a polysemantic unit mixes, and [[Polysemanticity]] is the phenomenon that makes one unit an unreliable unit of analysis. The high-frequency patterns of unconstrained optimization are, in the words of the Distill article that named the method, "the images kind of cheating": ways of activating neurons that do not occur in real life, which dominate the picture even when some genuine detection is also present. The rotation finding is, on this representation, evidence against the reading that the axis-aligned basis is a neutral choice: the source reads it as inconsistent with hypothesis 1 and consistent with hypothesis 2, that learning converges to a special basis in which explanatory factors align with individual units.