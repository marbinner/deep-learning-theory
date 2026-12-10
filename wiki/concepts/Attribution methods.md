---
type: concept
summary: Gradient-based attribution methods split a model's output into a share for each input feature, and the axioms and experiments that show when their maps mislead.
home: "[[Interpretability]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> An attribution method splits a model's output into a share for each input feature, the methods are compared by axioms that some satisfy and others break, and the resulting maps can change when the model's prediction does not.

**Attribution methods** compute, for one input, how much each input feature contributed to the model's output. The gradient of the output with respect to the input is the simplest of them: for a linear model it is the coefficient vector, and for a deep network it is the local sensitivity of the prediction at the input. [[sundararajan2017axiomatic]] argue that the gradient alone is not enough, because a network can be flat at the input while its output still depends on the feature, and they propose axioms that an attribution method should satisfy. The page is about the gradient-based methods, the axioms used to compare them, and the experiments that show when their maps mislead. The same question — which part of the computation produced an output — is asked of components and of training examples on other pages, with other methods.

## Intuition

For a linear model the prediction is a sum of terms, one per feature, and the attribution is the term: the weight of the feature times its value. [[sundararajan2017axiomatic]] take this as the model for a deep network, where the gradient at the input plays the part of the weight, and the product of the gradient and the input plays the part of the term. The product is the method called gradient-times-input, and it is one of the objects that the experiments below test.

A network built from rectified linear units is piecewise linear, so the gradient at the input describes the function only in the piece that contains the input. When the input lies where the function is flat, the gradient is zero although the output differs between the input and the baseline. [[sundararajan2017axiomatic]] make this the first axiom: a feature that differs between the input and a baseline, and whose difference changes the prediction, must receive a non-zero attribution.

The attribution is also counterfactual. It compares the prediction at the input with the prediction at a **baseline**, the input that represents the absence of the feature, such as a black image for an image classifier or a zero embedding for a text model. [[sundararajan2017axiomatic]] introduce the baseline into the definition for this reason, and note that earlier work on attribution had also pointed it out. The choice of baseline is not fixed by the method, and the maps depend on it.

Three properties are used to compare methods. [[Sensitivity of an attribution method|Sensitivity]] forbids the zero attribution of a feature that matters. [[Completeness of an attribution method|Completeness]] asks that the attributions add up to the difference between the prediction at the input and at the baseline, so that the split accounts for the whole change. The paper's second axiom, implementation invariance, requires that two networks that compute the same function, however differently they are wired, receive the same attributions. [[sundararajan2017axiomatic]] report that gradients break sensitivity, that deconvolution and guided backpropagation break it too, and that DeepLift and layer-wise relevance propagation break implementation invariance.

## The smallest model that shows it

A network with one input and one rectified linear unit is enough to see the first failure (Section 2.1 of [[sundararajan2017axiomatic]]). Take the function that is zero at zero, rises linearly to one at one, and stays at one above. At the input two, against the baseline zero, the prediction changes from zero to one, and the gradient at the input is zero because the function is flat there. The gradient attribution gives the only feature a share of zero.

![[Gradients violate sensitivity]]

The example is [[sundararajan2017axiomatic]]'s, and it is the reason sensitivity is stated as an axiom: a method that passes it cannot give this answer. The paper says that it turned to axioms because no empirical evaluation it could think of could separate the artefacts of perturbing the data, of a misbehaving model and of a misbehaving method. The example does not show that gradients fail at every input, only that they can, and the paper's second example puts the same failure in a two-variable network for deconvolution and guided backpropagation.

The same one-variable network shows what a complete method does with the example. The gradient is one on the first half of the line from the baseline to the input and zero on the second half, so its integral along the line is one half, and multiplying by the length of the line, two, gives one: the whole change from the baseline to the input is attributed to the one feature. This is what [[Integrated gradients (definition)|integrated gradients]] compute, and [[sundararajan2017axiomatic]] prove that every function that is differentiable almost everywhere and whose partial derivatives are integrable in Lebesgue's sense is treated this way.

The axioms do not determine a method by themselves. [[sundararajan2017axiomatic]] show that the path methods, which integrate the gradient along a curve from the baseline to the input, are the only methods that satisfy implementation invariance, the dummy part of sensitivity, linearity and completeness together, and that integrated gradients is the only path method that also treats symmetric features alike. They also give two networks that compute the same function and for which DeepLift and layer-wise relevance propagation attribute differently, which is what implementation invariance forbids.

## Formal statement

The object the methods compute is fixed first (Definition 1 of [[sundararajan2017axiomatic]]). An attribution is a vector with one entry per input feature, and the definition leaves open how the entries are computed, so it covers every method on this page.

![[Attribution of a prediction]]

Two of the properties that the methods are compared by are notes of their own (Sections 2.1 and 3 of [[sundararajan2017axiomatic]]). Sensitivity is about one feature that differs between the input and the baseline; completeness is about the sum of all the entries.

![[Sensitivity of an attribution method]]

![[Completeness of an attribution method]]

Integrated gradients are the method that the axioms single out (Section 3 of [[sundararajan2017axiomatic]]). The definition integrates the gradient along the straight line from the baseline to the input, so that the flat region that defeats the gradient at the input is crossed rather than sampled.

![[Integrated gradients (definition)]]

The completeness of the method is the theorem that makes the axioms pay (Proposition 1 of [[sundararajan2017axiomatic]]). It holds for the functions that a network built from sigmoids, rectified linear units and pooling computes, which are differentiable except on a set of measure zero.

![[Integrated gradients satisfy completeness]]

## Evidence and limits

The axioms say what a method should do at one input. The experiments ask what a method does on a trained network, and they find failures of a different kind: a map can be nearly independent of what the model learned ([[adebayo2018sanity]]), a ranking can be no better than chance ([[hooker2019benchmark]]), and a map can change under a transformation that leaves the prediction alone ([[kindermans2017unreliability]]).

The first kind is the most direct (Section 3.1 of [[adebayo2018sanity]]). Reinitialize the weights of a trained Inception v3 network block by block, from the output layer towards the input, and compute the guided backpropagation map after each step. The map stays close to the trained model's until the blocks nearest the input are reinitialized, while the gradient and GradCAM maps change as soon as the top blocks are.

![[Guided backpropagation is insensitive to the higher layers of a trained network]]

The second kind is about ranking (Section 4 of [[hooker2019benchmark]]). Remove the pixels that a method ranks highest, retrain the model on the modified data, and measure the test accuracy. If the ranking is informative, removing its top pixels should hurt the retrained model more than removing a random set. On ImageNet, Birdsnap and Food 101, the base methods — gradients, integrated gradients and guided backpropagation — do no better than the random ranking.

![[Base attribution methods do no better than a random ranking under remove-and-retrain]]

The third kind is about the baseline and the input representation (Section 3.3 of [[kindermans2017unreliability]]). A constant shift of the inputs can be absorbed by the biases of the first layer, so that two networks compute the same function on corresponding inputs; the predictions are identical, and the gradient-times-input maps are not. The map carries the shift with it.

![[A constant shift of the input changes gradient-times-input attributions but not the prediction]]

What the evidence does not show is as important as what it does. All three experiments are on image classification, with a handful of architectures and datasets, and [[adebayo2018sanity]] present their tests as sanity checks to perform before deploying a method, not as a verdict on it. [[hooker2019benchmark]] retrain the model on the modified data, so the model that is evaluated is not the one whose importance estimates were ranked, and they discuss the case of redundant features in which the measure can be misleading. The axioms of [[sundararajan2017axiomatic]] are conditions the authors say every attribution method must satisfy, although they do not claim that integrated gradients is the only method that satisfies them. Two complete path methods can also split the same total differently: for the minimum of two inputs, the paper notes that integrated gradients attributes the whole change to the critical variable, while the Shapley-Shubik method splits it equally, and that it is somewhat subjective to prefer one (Remark 5).

Two positive results stand beside the negative ones. [[hooker2019benchmark]] find that SmoothGrad-Squared and VarGrad, which average squared estimates or take the variance of noisy estimates, far outperform the base methods and the random ranking, although the paper says that why they work is not understood. [[kindermans2017unreliability]] find that PatternAttribution, whose reference point is fixed by the covariance of the data, gives the same map for the shifted networks, and that raw gradients and guided backpropagation are also unchanged by the shift. [[adebayo2018sanity]] present their tests as sanity checks to perform before deploying a method, and [[kindermans2017unreliability]] present input invariance as a prerequisite; neither paper shows that a method that passes its test is faithful.

## Relation to other ideas

**Attribution to components.** The question of which part of a computation produced an output is asked of attention heads and neurons as well as of input features. [[Activation patching]] replaces the activations on one input with those from another to locate the components that matter, and [[Attribution graphs]] trace a single prompt through a sparse replacement model. These methods intervene on the computation rather than differentiating it, and [[Circuits and mechanistic interpretability]] is where the accounts they support are collected.

**Attribution to training data.** [[Influence functions and data attribution]] asks which training examples caused a prediction, a different object from the input features of one example, and one that the gradient methods on this page do not measure.

**Features rather than inputs.** The entries of an attribution are input features — pixels, tokens, coordinates — and not the features that a network represents. [[Sparse autoencoders]] learn an overcomplete dictionary of directions in activation space, and the [[Linear representation hypothesis]] is the claim that concepts are among those directions. An attribution over such features would be a different object from every method on this page.

**Illusions.** A map that looks like a mechanism can be an artefact of the method. [[Interpretability illusions]] collects interpretability findings that look like mechanisms and are artefacts of the method, and the guided backpropagation result above is one of them: [[adebayo2018sanity]] interpret the stable maps as a sign that the method behaves like an edge detector, which depends on the input and not on the higher layers.

**Open questions.** No experiment on this page has a ground truth for the attribution, and each measures a different proxy: the change of the map under randomization, the accuracy of a retrained model, the invariance of the map under a transformation. [[adebayo2018sanity]] present their tests as sanity checks to perform before deploying a method, and [[hooker2019benchmark]] present ROAR as an empirical measure of the approximate accuracy of an estimate; both call for further evaluation, and neither settles what an attribution would have to satisfy to be faithful.
