---
type: concept
summary: Fitting a classifier to a model's internal representations to read out a property, and why its accuracy shows what is decodable rather than what the model uses.
home: "[[Interpretability]]"
prerequisites: ["[[Linear representation hypothesis]]"]
status: partial
review: draft
---

> [!claim]
> A probing classifier shows that a property can be decoded from a representation; its accuracy does not, on its own, show that the model uses the property in its computation.

Probing is the practice of fitting a small classifier to the internal representations of a trained network and reading the classifier's accuracy as evidence about what those representations contain. On a masked language model ([[Masked language modeling]]) the representation of a token is read from its context while the token itself is hidden, and the properties a probe reads are annotations of that text. It is among the cheapest and most widely used methods of mechanistic interpretability: it needs no change to the model and no retraining, only a labelled sample of the property and a forward pass through the model. Its results are often the first evidence that a network's layers carry part-of-speech, syntax, entities, or a concept direction, and they are easy to over-read. A probe measures what a chosen classifier can extract from a representation. Whether the model itself uses that information, and whether the representation contains it in a form the model reads, are further questions that probing alone does not answer.

## Intuition

A probe is fitted after training and changes nothing in the model. Its input is a representation of one input, such as the vector at one layer for one token, and its output is a label for a property of that input. Two very different things can make its accuracy high.

The first is that the representation carries the property in a form the probe can extract: the information is present, and a simple function of the vector recovers it. The second is that the probe has enough capacity to compute the property itself from what the representation makes easy to read. A representation of text contains the identity of each word, and many properties, such as a word's part of speech, are strongly predicted by its identity. A probe with a large hidden layer can therefore learn a map from word types to labels and never use the part of speech that the representation encodes. The accuracy is real, but it is a fact about the probe.

The gap between the two is what a control condition measures. If the probe is also trained on a task of the same form whose labels are random given the word type, then its accuracy there is accuracy that only memorization can produce. The difference between the two accuracies, the selectivity, measures how much of the probe's accuracy the control task cannot produce, and so how much of it is not the probe's own memory. It does not by itself show that the model uses anything.

A probe can also succeed on a property that the model does not need. Making the property undecodable, by removing the directions a linear probe uses, and then measuring the model's accuracy on its own task is the complementary test: it asks not what can be read but what the prediction depends on.

## The smallest model that shows it

The smallest case is a representation that determines a word's type and a probe that is allowed to learn any map from the type to a label. A probe with a hidden layer can store that map for every type in its training sample, so it can reach high accuracy on labels that are random given the type, and that represent nothing about the language. On the first contextual layer of ELMo, an MLP probe with 1000 hidden units reaches nearly the same accuracy on such a control task as on part-of-speech tagging, while a linear probe on the same representations reaches a much lower control accuracy at the same linguistic accuracy, in the experiment of [[hewitt2019designing]]. The representation is the same in both cases, and the difference between the probes is what each of them can memorize.

The same picture holds in the other direction. A linear probe on [[BERT]]-base recovers all six linguistic properties that [[elazar2021amnesic]] study, above the majority rate. Removing the directions that carry the properties from the representation leaves word prediction unharmed for phrase boundaries, and much worse for dependency labels and fine-grained part of speech. The probe is accurate on all six, and how much word prediction depends on each of them differs widely.

## Formal statement

A probing experiment is fixed by the model and the layer that supply the representation, the property and the sample it is scored on, and the classifier that is the probe. The first definition makes the probe precise, and the second the control condition that puts its accuracy in context.

![[Probing classifier]]

![[Control task]]

The two accuracies are combined into one number. A probe whose selectivity is near zero scores as well on random outputs as on the property, and its accuracy on the property then does not separate the representation from the probe.

![[Probe selectivity]]

The definition alone does not say how large the effect is. On ELMo, an MLP probe with popular hyperparameters reaches control-task accuracy close to its linguistic accuracy, so that a large part of its reported accuracy could be produced without the part of speech that the representation encodes.

![[MLP probes on ELMo memorize a random control task]]

## Evidence and limits

![[Probe accuracy does not track what BERT uses in word prediction]]

The two findings are the two halves of the same caution. A probe can be accurate because the probe memorized, and a probe can be accurate on information the model does not use. The review of [[belinkov2022probing]] organises the corrections that have been proposed for the framework. Control tasks put the probe's own capacity in view; control functions apply a transformation to the representation and compare the information about the property before and after; control datasets train the model on data in which the property has one value, so that the model has no use for it; and the minimum description length of the probe and the labels counts the total information needed to transmit the property and the probe, so that the probe's complexity enters the comparison. The review also states what the framework cannot do on its own: it reports a correlation between a representation and a property, and an intervention is needed to ask whether the model's predictions depend on the property.

The accuracy of a probe depends on the probe family and on its regularization, so two probes of one representation can rank differently from two representations under one probe. In the ELMo experiments, dropout, the usual way of controlling an MLP probe, did not consistently raise selectivity, while a smaller hidden state, a smaller training sample or weight decay did; and a comparison of the two ELMo layers by accuracy alone gave the opposite answer to the comparison by selectivity. A probing result is therefore a statement about a pair of a representation and a probe, and the pair has to be reported.

Three limits apply to the finding on BERT. The properties are removed only in their linearly decodable form, the number of directions removed differs between properties, and the intervention is on a representation and not on a component of the model. The paper reports that restoring the removed property to the representation recovers the original accuracy in most cases but not all, so some other information goes with it. The comparison is between properties within one model, not a ranking of their importance.

The control task is defined for word-level properties, where a word type can be given a fixed random label. The review of [[belinkov2022probing]] notes that it is less clear how to design one for a sentence-level property, and the evidence for the method is from English part-of-speech tagging and dependency prediction.

## Relation to other ideas

Probing is one standard test of the [[Linear representation hypothesis]], the claim that concepts are directions in a model's activation space. The coefficients of a linear probe that reads a concept are a direction in that space, and in a softmax language model the direction of the probe for a concept can coincide with a direction the model itself uses at its output. [[A concept direction acts as a linear probe]] shows that, conditioned on the output being one of a counterfactual pair of tokens, the log-odds of the pair are linear in the context vector with the concept's unembedding direction, up to a positive scale, as coefficients.

The question that probing leaves open is the one the causal methods address. [[Activation patching]] replaces a component's activations on one input with those from another and measures the change in the output; [[Causal abstraction]] asks when a high-level description of a computation is faithful to the network; the amnesic intervention of [[elazar2021amnesic]] removes a property from a representation and measures the change in the model's own accuracy. [[Automated circuit discovery]] searches for the subgraph responsible for a behaviour, and [[Attribution methods]] attribute an output to inputs or components. Each of these asks what the model does with the information, where a probe asks what is there.

A probe reads one property at a time, in a representation that may hold many properties in superposition. [[Superposition]] is the phenomenon in which a network represents more features than it has dimensions, and a probe for one feature then reads a direction that overlaps with others. [[Sparse autoencoders]] take the complementary approach, learning an overcomplete dictionary of directions from the activations and reading many features at once, and [[Evaluating sparse autoencoders]] asks how their features compare with the ones a probe finds. The failure that probing is designed to catch is the [[Interpretability illusions|interpretability illusion]]: a finding that looks like a mechanism and is an artefact of the method, and the control conditions above are the part of probing that separates the two.