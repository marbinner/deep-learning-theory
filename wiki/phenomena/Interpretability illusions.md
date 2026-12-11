---
type: phenomenon
summary: "Findings of interpretability methods that look like mechanisms and are artefacts of the method, the corpus it was shown or the intervention it makes."
home: "[[Interpretability]]"
prerequisites: ["[[Circuits and mechanistic interpretability]]"]
frameworks: []
models: []
architectures: ["[[Transformers]]", "[[Convolutional networks]]"]
status: partial
review: draft
---

> [!claim]
> An interpretability method can report a mechanism inside a network that is not there: the finding can be produced by the corpus the method was shown, by the geometry of the activation space, or by the intervention the method makes.

**Interpretability illusions** are findings of an interpretability method that look like a fact about a trained network and do not survive a control that changes the thing the finding is supposed to depend on. The control differs from case to case: show the same method another corpus, apply the same neuron-reading procedure to a direction chosen at random, or randomize the weights of the model whose attribution is computed. [[bolukbasi2021interpretability]] named the effect for a language model: they read individual neurons of [[BERT]] by the sentences that most strongly activate them, and found that the reading changes with the corpus and that a random direction is read just as confidently. [[makelov2023subspace]] used the name for a different failure, in which subspace activation patching creates the subspace it appears to find. [[adebayo2018sanity]] had reported the same shape for saliency maps earlier, without the name: a map that barely changes when the model's weights are randomized is not a map of what the model computes.

A finding can be an artefact of the data it was shown, of the algebra of an intervention, or of a computation that mostly ignores the model. None of the three papers offers a criterion that decides whether a finding is an artefact, and none shows that its control is sufficient; [[adebayo2018sanity]] offers its two randomization tests as a methodology that applies to any explanation method (Section 1).

## The phenomenon

The clearest case is a method with no intervention in the model at all. Read a direction in an activation space by the inputs whose activations have the largest projection on it, and the inputs that come back share a pattern.

![[The concept suggested by a BERT neuron changes with the corpus]]

The pattern is a property of the sentences that the corpus supplies, and it changes when the corpus does. Each corpus of [[English sentence corpora]] is a narrow slice of English, so the sentences at the extreme of one direction are a coherent set — questions about song titles, say — whether or not the direction has anything to do with song titles. The paper's own example is neuron 221, which suggests song titles on Quora question pairs, historical events on Wikipedia passages and actions with objects in novels ([[bolukbasi2021interpretability]], Section 1).

The control that makes this an illusion rather than a curiosity is a direction chosen at random.

![[Random directions in BERT's embedding space look as interpretable as neurons]]

A random direction is drawn without regard to the network, so a concept reported for it is not evidence about what the network computes. The rates are close — 82% of random-direction sets against 80% of neuron sets — and both stand far above the 14% of sets of ten sentences drawn at random; [[bolukbasi2021interpretability]] attributes what the reader sees to the idiosyncrasy of the corpora and to the local coherence of the embedding space rather than to the neuron (Sections 5.1 and 5.2).

## The smallest model that shows it

The second case needs an intervention, and its mechanism is pure linear algebra. Activation patching along a direction replaces the projection of a component's activation on that direction with its value from another input and leaves the rest unchanged ([[makelov2023subspace]], Section 3.1); if the direction is the sum of a part that tells the two inputs apart and a part that can move the output, the patch moves the output through the second part although the first part does the telling.

![[Patching along a subspace can move a model's output through a direction the data never excites]]

In the three-unit network the patched activation has, in the dormant second unit, half the difference of the two inputs, and the output reads that unit with weight two, so the difference comes out exactly as the input of the second example. Nothing in the network needed a unit that carries the input twice: the arithmetic of the patch supplies one. [[makelov2023subspace]] notes that the labels *causally disconnected*, *dormant* and *faithful* depend on the basis, and that a rotation of the hidden layer turns the illusory direction into the faithful one.

## Explanations

For the neuron reading, [[bolukbasi2021interpretability]] gives three sources and tests them. The first is that the corpora are different slices of English, so the same direction reaches a different region on each.

![[The corpora of the BERT analysis occupy distinct regions of its embedding space]]

The second is that the space has local structure, so a direction that points into a cluster of sentences about one topic picks out the topic without encoding it.

![[Patterns among top activating sentences come from local geometry in BERT's embedding space]]

The third source is the annotators, who differ in how readily they see a pattern, and [[bolukbasi2021interpretability]] reports the disagreement rather than removing it (Section 5.3).

For subspace patching, [[makelov2023subspace]] explains the effect by the decomposition of the patched direction into a part in the kernel of the layer's output projection and a part in its row space; only the second part can reach the output, and the patch activates it (Section 3.2).

![[Subspace activation patching finds a name-position direction in an MLP layer that does not carry it]]

[[makelov2023subspace]] reads the finding as a subspace that appears to carry the name position while getting its effect from a part that cannot reach the output, which is why removing that part cuts the effect and why patching the whole layer does not reproduce it (Section 4.4). The paper reports the same mechanism in fact editing, where it explains why a rank-1 edit can work on weights that do not hold the fact (Section 6).

For saliency maps, [[adebayo2018sanity]] explains the invariance by the map being computed from the input more than from the model (Section 5).

![[Guided backpropagation survives randomizing the upper layers of a trained classifier]]

[[adebayo2018sanity]] supports this with a linear model, in which the gradient is the weight vector and so passes the test, and with a one-layer convolutional network with sum pooling, in which the gradient at a pixel depends on the local pattern of ReLU activations and so traces edges (Section 5.3). The map resembles an edge detector, which uses neither the model nor the training data.

## How robust is it?

The three findings survive the checks their own papers run, and each paper states where its evidence stops.

The neuron reading on Quora question pairs is not an effect of a few outlier sentences: [[bolukbasi2021interpretability]] reports that the illusion persists there when the most distant 1% and 10% of sentences are omitted (Section 5.2.2). The paper reports the reading on all four corpora of [[English sentence corpora]], with an average of 2.5 distinct patterns per neuron across them (Section 4). The subspace finding is not an effect of a 1-dimensional choice: the paper reports it for 100-dimensional subspaces as well, with an effect slightly stronger than for one dimension, and it evaluates the subspaces on held-out data with different names and templates (Section 4.4 and Appendix B.6). It also reports an experiment in which a subspace is trained on the activations of randomly sampled MLP weights and the patched-minus-unpatched output of that random layer is added to the real output of layer 8: the subspace found there reduces the logit difference even more, which the paper reads as saying that the existence of the subspace is less about what information the layer holds than about where the layer sits (Appendix B.5).

What each paper does *not* claim is as important. [[adebayo2018sanity]] says its tests measure sensitivity to the weights and the labels, not correctness, so a method that passes them can still give a misleading explanation (Section 6). [[makelov2023subspace]] reports two settings, the IOI task in GPT-2 small and factual recall in GPT2-XL, and argues, rather than measures, that the mechanism is common; it also reports a case in the residual stream after the same layer where the direction does survive the same ablations, so the test separates a faithful subspace from an illusory one rather than rejecting subspace patching. [[bolukbasi2021interpretability]] recommends running an interpretation on more than one corpus, and offers that as a recommendation from its findings, not as a guarantee.

## Relation to other ideas

The illusions are the negative side of the methods the rest of the hub describes, and each is a caution for a method that reads features out of activations. The sharpest of the controls is [[bolukbasi2021interpretability]]'s: a pattern that a reader finds for a direction drawn at random is not evidence about the network, whatever the reader sees. A probe is a classifier on activations, and the same question arises of whether its accuracy reflects a feature the model uses, which is what [[Probing]] is about. The vocabulary of the second case — a component that carries a variable for a downstream component — is the vocabulary of [[Causal abstraction]], and [[makelov2023subspace]] is a warning about how an intervention can create the variable whose causal role it then measures. The neurons of the first case, which respond to several unrelated things, are what [[Polysemanticity]] describes.

## What is not understood

No paper here gives a general criterion for when an interpretability finding is an artefact. Each proposes a control — a second corpus, a random direction, a decomposition of the patched direction, a randomization of the weights — and none shows that its control is enough, or that a method which passes it is reading the network. [[adebayo2018sanity]] says this directly: its tests can rule a method out for a task and cannot rule it in. [[makelov2023subspace]] goes further and says that the notion of a "true" mechanistic explanation, against which an illusory one would be defined, is itself conceptually difficult, so its claim rests on several separate observations about the model's workings rather than on a definition (Section 8).

[[bolukbasi2021interpretability]] states the data-idiosyncrasy explanation for sentence embeddings of one model; [[makelov2023subspace]] states the patching explanation for MLP layers with a down-projection, and its test presupposes that structure; [[adebayo2018sanity]] supports the saliency explanation with one linear model and one convolutional layer. Whether the same failure appears in the methods now used on large language models — sparse autoencoders, attribution graphs, circuit discovery — is measured in none of the papers here, though [[makelov2023subspace]] says what a validation beyond an end-to-end effect would look like (Section 8).

Finally, the two papers set out different standards. [[makelov2023subspace]] treats a subspace as validated when mechanistic experiments beyond an end-to-end causal effect support it, and reports one such subspace (Section 5); [[bolukbasi2021interpretability]] recommends running an interpretation on more than one corpus, and offers that as a recommendation from its findings rather than as a test.
