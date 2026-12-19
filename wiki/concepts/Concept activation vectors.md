---
type: concept
summary: "Directions in activation space that stand for a concept given by examples, and tests of how sensitive a class's output is to them."
home: "[[Interpretability]]"
prerequisites: ["[[Probing]]", "[[Linear representation hypothesis]]"]
frameworks: []
models: []
architectures: ["[[Convolutional networks]]", "[[Transformers]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> A concept direction found from examples says what a network's activations can be read for, and its score says how the output moves along that direction at one layer; neither says that the network uses the concept.

**Concept activation vectors** are directions in the activation space of a trained network that stand for a concept an analyst chooses, given as a set of examples rather than as a label of the network's own task. The concept "striped" is defined by photos of striped things and a set of random photos; a linear classifier separates the two sets' activations at one layer, and the normal of its separating hyperplane is the [[Concept activation vector|concept activation vector]] ([[kim2018tcav]], Section 3.2). Testing with CAVs, or [[TCAV]], then measures, over a whole class, the fraction of its inputs whose output rises when the activations are pushed a little in that direction ([[kim2018tcav]], Section 3.4). The method asks about a concept the analyst names and not one the network was trained to predict, and it needs no retraining ([[kim2018tcav]], Sections 3.1 and 3.2). What it reports is a property of a direction and of the layer it was found in, and the two studies below measure what that leaves out: the same concept gives contradictory scores in different layers of one network, and a vector of one concept scores highly for a class it has no part in when the concept co-occurs with another in the training data ([[nicolson2024explaining]], Sections 6.1 and 6.2).

```figure
id: concept-activation-vector
title: A concept vector separates two sets of activations, and its score is a sign of a derivative
about: A schematic of the construction of [[Concept activation vector]] and of [[TCAV]] as [[nicolson2024explaining]] Section 2 states it: the activations of the concept's examples and of random ones fill two lobes of one layer's activation space, the separating hyperplane of a linear classifier between them has the concept vector as its normal, and the TCAV score of a class counts the fraction of the class's inputs whose derivative along that vector is positive.
frame: -1 .. 11 | -1 .. 5
region: (0.4, 0.4) (3.2, 0.2) (4.2, 1.6) (2.0, 2.2) (0.4, 1.6) | activations of the concept's examples | center
region: (6.6, 2.6) (9.8, 2.2) (10.6, 3.8) (8.4, 4.6) (6.8, 4.0) | activations of random examples | center
line: (4.6, -0.6) (6.0, 4.6) | the separating hyperplane | right
arrow: (3.4, 1.4) (5.2, 2.4) | *v*, the concept vector | above
dot: (8.0, 3.0) | an input of the class | above
```

## Intuition

A concept is a word, and a network has no word in it. The way in is to give the concept as examples and let the network's own activations say what the examples have in common. Take the activations of the concept's examples at one layer and the activations of a second set of inputs drawn from the same distribution without the concept; a linear classifier that separates the two clusters has a normal, and that normal points along the direction in which the concept's examples differ from the others ([[kim2018tcav]], Section 3.2). This is the same object a [[Probing classifier|probe]] finds — a classifier fitted to a labelled set of activations without changing the network — and the difference is what the classifier is trained to separate: a concept vector separates one concept from its absence, while a probe separates whatever property its sample labels ([[Probing]]).

The vector on its own is a direction in a space with no units, so the method turns it into a measurement. Push an input's activations a little along the vector and watch the network's output for one class: the derivative of that output in the direction of the vector says whether the input moves toward or away from the class. The score of a concept for a class is the fraction of the class's inputs for which the derivative is positive, and a score above the fraction that random vectors give counts as a concept the class is sensitive to ([[kim2018tcav]], Sections 3.4 and 3.5). The fraction is computed per layer, because the vector was found in one layer.

Two things follow that make the method easy to over-read, and both are measured rather than argued. The first is that a direction is found in a layer and the network's later layers read it differently: the score is a statement about the layer, and [[nicolson2024explaining]] finds layers of one network disagreeing about the same concept (Section 6.1). The second is that the examples define the vector, so a vector of one concept carries whatever else the examples showed, which the same paper measures on synthetic images where the concept–class relation is known by construction (Section 6.2). The paper's own reading is that a high score for a co-occurring concept need not mean the model uses it (Section 6.2).

## The smallest model that shows it

The smallest setting is the one the paper builds: three versions of one synthetic dataset whose shapes and colours carry a class relation known by construction, differing only in how strongly two concepts are associated. Take the version where a concept and a second one only ever co-occur, and a class of inputs whose members differ in a second property that the training data always paired with the concept's. The derivative along the concept vector is positive for most of them, so the score is high, and the network's predictions on those same inputs are none the worse when the second property is removed: the score measured the association in the probe dataset, and not the computation of the class. This is the situation of [[A concept vector found from one concept's examples also separates the activations of a concept that co-occurs with it]], which [[nicolson2024explaining]] builds on rendered shapes whose concept–class relation is known by construction, and which is why that paper can say which of the two the score reflects.

In the ResNet-50 of [[nicolson2024explaining]] the linear classifiers of the striped concept reach above 96 per cent accuracy in each layer tested, which the paper reads as the concept being encoded in each of them, and yet the TCAV scores of the concept contradict each other across the layers (Section 6.1).

## Formal statement

The object is the normal of a linear classifier between two sets of activations, and the measurement is a sign of a derivative over a class. Both are the definitions of [[kim2018tcav]] Sections 3.2 and 3.4, with the notation of [[Concept activation vector]].

![[Concept activation vector]]

Four statements are on this page: one on what the vector is used for, one on what its training data does, and two on what its scores do not carry.

![[Intervening along a truth probe direction changes a model's true/false judgments]]

Adding or subtracting a probe's direction to the hidden states it was found in changes the model's true/false judgment in the direction of the intervention, which is what makes the direction more than a reading of the representation ([[marks2024geometry]], Section 6); the same paper's [[Training on statements and their opposites improves a truth probe's generalization to other datasets]] reports what the training data does to the direction (Section 5.3).

![[The striped concept's TCAV score for a class changes sign across the layers of one ResNet-50]]

![[A concept vector found from one concept's examples also separates the activations of a concept that co-occurs with it]]

## Under which conditions

| Statement | data | target | architecture | objective | algorithm | how it is known |
| --- | --- | --- | --- | --- | --- | --- |
| Intervening along a truth probe direction changes a model's true/false judgments | curated true/false statements | true/false labels | transformers | causal language modeling | activation steering | empirical |
| Training on statements and their opposites improves a truth probe's generalization to other datasets | curated true/false statements with negations | true/false labels | transformers | causal language modeling | mass-mean probing | empirical |
| The striped concept's TCAV score for a class changes sign across the layers of one ResNet-50 | ImageNet | ImageNet classes | convolutional networks | not reported | activation steering | empirical |
| A concept vector found from one concept's examples also separates the activations of a concept that co-occurs with it | synthetic Elements dataset | class of striped triangles | convolutional networks | not reported | activation steering | empirical |

The conditions on each part are those the notes record: `not reported` where the source of a statement does not say, and the four statements have nothing to prove — every one of them is a measurement on the models and datasets of its paper.

## Evidence and limits

The direction is more than a reading in one experiment. On LLaMA-2 13B and 70B, adding a probe's direction to the hidden states it names changes the model's TRUE/FALSE probability difference in the direction of the intervention, and mass-mean directions, the difference between the mean true and mean false representations, do better than logistic-regression and contrast-consistent-search directions in 7 of the 8 conditions tested, although the three probe types reach similar classification accuracy ([[marks2024geometry]], Section 6). The same paper reports that training a truth probe on a statement and its negations raises its average accuracy on datasets it was not trained on, an effect the paper reads as the probe leaning less on features whose correlation with truth differs between a statement and its opposite ([[marks2024geometry]], Section 5.3); the improvement is concentrated on negated statements, and the interventions improved for `cities` when trained on it with its negations but not for `larger_than` when trained on it with `smaller_than`, which the paper reads as showing that there is more to be understood about how training on datasets and their opposites affects truth probes (Section 6.2).

What the scores do not carry is measured on two networks with a known concept–class relation. In one ResNet-50 trained on ImageNet the striped concept's linear classifiers reach above 96 per cent accuracy in every layer tested, and yet the penultimate layer says that stripes raise the likelihood of the tiger and leopard classes while the earlier layers show no sensitivity to them; complete disagreement across the layers tested is uncommon — 2.1 per cent of the significant scores had a layer consistency score of zero for a selection of six classes and sixteen concepts, against 5.5 per cent on a synthetic dataset — and 14 per cent and 23 per cent were at most 0.5 ([[nicolson2024explaining]], Section 6.1). The layer consistency score is the paper's own metric, it counts agreement in sign and not the size of an effect, and it depends on how the perturbation is scaled.

The second measurement is of entanglement. On a synthetic Elements dataset, in the version where only triangles are red the cosine similarity between the red and the triangle vectors is positive, and in the version where the two only ever co-occur it approaches the similarity of a vector with itself; on the version where only triangles are red the red vector scores highly for the class of striped triangles, although 2,374 of the 5,000 test images of that class are striped triangles and none is misclassified, so the paper reads the prediction as not going through the colour ([[nicolson2024explaining]], Section 6.2). A high score is thus not evidence that the model uses the concept, and the paper's own control is the accuracy of the class predictions on the images in question.

The evidence on this page is of three papers and no theorem. Nothing here says when a concept vector recovers the direction a model uses: [[Platonic representation hypothesis]] and the results on the [[Linear representation hypothesis]] are about directions that a model itself represents, and a concept vector is a direction fitted after training to a sample an analyst chose ([[kim2018tcav]], Section 3.1). The measurements are on two architectures and, on the language side, on curated statements of simple templates rather than on free-form text.

## Relation to other ideas

A concept vector is a [[Probing classifier|probe]] whose labels are a concept and its absence, and the caution of [[Probing]] applies to it unchanged: a probe reports what is decodable from a representation, and its accuracy or its normal is not evidence of what the model computes. This caution is the wiki's own: none of the three papers below states it, and each instead measures what a score does and does not show. [[Linear probes]] are the same construction read one way, and the difference between them is the choice of the two sets: the positive set of a concept vector is chosen by the analyst, and the negative set is usually random inputs from the training distribution, which is why the co-occurrence result above has the force it has ([[nicolson2024explaining]], Section 6.2).

The same object appears on the intervention side under another name. The difference between the mean activations of two classes is the steering vector of [[Activation steering]] and of [[Contrastive activation addition]], and [[Mass-mean probing]] takes it as the direction of a probe without fitting anything ([[marks2024geometry]], Section 5.1); the results on truth directions compare that direction with the maximum-margin one that logistic regression finds and report the difference in what each does when added to an activation (Section 6). A difference in means is read there as the direction of a probe, while a concept vector is read here as the normal of a classifier; both are directions fitted to labelled activations after training, and the intervention results say what each does to the model's output.

What a concept vector leaves out is what [[Concept erasure]] acts on and what [[Automated circuit discovery]] searches for: erasure removes the directions a probe reads and measures the effect on the model's own task, and circuit discovery asks which components a behaviour goes through. The failures this page records are instances of the [[Interpretability illusions|interpretability illusion]], a finding that looks like a fact about a network and is a property of the method. The significance test against random CAVs is kim2018tcav's own control (Section 3.5); [[nicolson2024explaining]] recommends creating CAVs for multiple layers, verifying expected dependencies between related concepts and visualising concept-vector spatial dependence with spatial norms (Section 7).