---
type: concept
summary: "A linear probe is a linear classifier fitted to a model's activations to read out a property; its accuracy shows the property is linearly decodable, not that the model uses it."
home: "[[Interpretability]]"
prerequisites: ["[[Probing]]", "[[Linear representation hypothesis]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A linear probe shows that a property can be read from a representation by a linear map; its accuracy does not show that the property is represented linearly, nor that the model uses the property.

A **linear probe** is a linear classifier fitted to the internal activations of a trained model to predict a property of its input, and read as evidence about what those activations contain. Linear probes are among the probe families in use: early probing papers used linear functions, and they are still used, though multi-layer perceptron probes are at least as popular ([[hewitt2019designing]], Section 1). A linear map is the simplest function that can separate one property from another, and its coefficients are a direction in the activation space; the [[Linear representation hypothesis]] is the claim that concepts are such directions. The probe is fitted after the model is trained and changes no parameter of it, so its accuracy is a fact about a pair of a representation and a probe, not about the model alone. A linear probe that reads a property well shows that the property is *linearly decodable* from the representation: some linear map of the activation recovers it. That is a weaker and more specific claim than that the property is present, and a different one from that the model uses the property in its computation. This page is about what a linear probe measures, what its accuracy does and does not show, and the evidence that has been read from it.

## Intuition

A linear probe is a map from an activation $h$ to a score for each value of a property $z$, and the predicted value is the one with the highest score. For a property with a few values the score is a linear function of $h$; for a property with many values, such as a part-of-speech tag, the probe is a softmax of an affine map, one row of weights per tag. The probe is trained to make the score of the true value large on a labelled sample, and nothing else.

Two very different things can make its accuracy high, and the probe alone does not tell them apart. The first is that the representation carries the property in a form a linear map can extract: the information is present, and a direction in the activation space recovers it. The second is that the probe has found a direction that correlates with the property without the representation carrying it as a direction — for example, because the property is predictable from a feature the representation happens to encode linearly, such as the identity of a word. A linear probe cannot by itself say which of the two is at work; this ambiguity is the one the control tasks of [[hewitt2019designing]] are designed to expose.

What a linear probe *does* measure is linear decodability. If a linear map of the activation separates the values of the property, then the property is linearly decodable from the activation, and the probe's accuracy is evidence of that. If no linear map separates them, the probe's accuracy is low, and the property is not linearly decodable — but it may still be present in the activation in a nonlinear form, which a more complex probe can read. The accuracy of a linear probe is therefore a statement about the representation *and* the probe family together: it is an upper bound on what a linear readout can extract, and nothing more.

## The smallest model that shows it

The smallest case is a representation that determines a word's type and a probe that is allowed to learn any linear map from the type to a label. A representation of text carries the identity of each word, and many properties, such as a word's part of speech, are strongly predicted by its identity. A linear probe can therefore learn a map from word types to tags and reach high accuracy on a property whose labels are assigned at random by word type — accuracy that no readout of the part of speech could produce. On the first contextual layer of ELMo, a linear probe reaches $71.2$ accuracy on such a [[Control task|control task]] for part-of-speech tagging, against $97.2$ on the tagging itself; an MLP probe with one hidden layer reaches $92.8$ and $97.3$ ([[hewitt2019designing]]). The control labels are random by word type, and the paper's ceiling on control accuracy is the fraction of evaluation tokens whose types occur in the training set, plus chance accuracy on the rest; the paper reads the small linguistic-accuracy gain of the MLP over the linear probe as explained by increased probe expressivity, and notes that bilinear and linear probes themselves show a significant capacity for memorization.

The same representation read with a different target shows the other side. In an Othello-playing transformer, a linear probe on the residual stream recovers the board state when each tile is encoded relative to the player whose turn it is, and fails when the tiles are encoded by their absolute colours; a two-layer probe succeeds in the absolute case ([[li2023emergent]]; [[nanda2023emergent]]). The board is the same in both readings; what differs is the encoding the probe is asked to read, and the follow-up paper draws the lesson itself: how we choose to interpret linear or non-linear encodings can be relative to how we see the world ([[nanda2023emergent]], Section 6.1). A linear probe's accuracy is therefore a fact about the pair of the representation and the target the probe is given, and the target is a choice the interpreter makes.

## Formal statement

A linear probe is a [[Probing classifier|probing classifier]] whose output is a softmax of an affine map of the representation; the definition of the probe and of the control condition that puts its accuracy in context are on the [[Probing]] page. What is specific to the linear case is what its accuracy measures and what the information-theoretic analysis says about it.

The quantity that information-theoretic probing takes a probe's accuracy to estimate is the mutual information between the representation and the property, and a probe's empirical cross-entropy is a lower bound on it, tighter the better the probe predicts the property:

![[Mutual information of a representation with a property]]

The bound is what makes probe complexity matter. A more complex probe gives a tighter estimate of how much information the representation carries, so the choice of probe family is not a nuisance to be controlled but part of what the estimate says. The paper that introduces this reading argues that one should always take the probe that performs best on the task, whatever its complexity, since the best-performing probe gives the tightest bound on the mutual information ([[pimentel2020information]], Section 2.3).

The information-theoretic analysis also bounds what any probe of a contextual representation can read. Under the assumption that every contextualized embedding is unique, a contextual representation of a sentence carries no more information about a word-level property than the sentence itself:

![[Unique contextual embeddings]]

![[A contextual representation carries as much information as its sentence]]

The theorem is about the representation, not the probe: no probe of the representation, linear or not, can extract more about a word-level property than a probe of the sentence. It does not say that the representation is hard to probe, and the paper notes that the result is not BERT-specific: it rests on the data-processing inequality being tight for bijections.

The empirical results are about linear decodability in particular models. On ELMo, a linear probe is more selective than an MLP probe on part-of-speech tagging, at nearly the same linguistic accuracy:

![[A linear probe is selective on ELMo part-of-speech tagging]]

In an Othello-playing transformer, the board state is linearly encoded relative to the player, and the probe's directions can be added to the residual stream to change the predicted moves:

![[The board state of OthelloGPT is linearly encoded relative to the player]]

The same board, read in absolute colours, does not read out linearly: a linear probe on the absolute-colour board state has error rates that never dip below $20\%$ and tops out at $75.0\%$ accuracy, and a two-layer MLP probe is significantly better, reaching $98.7\%$ ([[li2023emergent]]; [[nanda2023emergent]], Table 1). Li et al. read this as suggesting that if there is an internal representation of the board state, it does not have a simple linear form:

![[A nonlinear probe recovers the board state of Othello-GPT]]

## Evidence and limits

The evidence for what a linear probe shows is the evidence for linear decodability, and the three results above are of three kinds. The ELMo result is a comparison of probe families on one representation: the linear probe is more selective than the MLP, and the paper reads this as evidence that much of the part-of-speech information of ELMo is extractable linearly, while some information about syntactic trees is not available to a bilinear function; it is not evidence that the model uses the information. The Othello results are a linear probe succeeding and a nonlinear probe succeeding on the same activations under two targets: the follow-up paper reads the pair as showing that how we choose to interpret linear or non-linear encodings can be relative to how we see the world, and that a failed linear probe does not mean the state is absent.

The limits are the limits of probing generally. A probe is fitted to the representation it reads, so its accuracy is evidence that the information is decodable and not that the model computes with it: probing gives no evidence for or against the model's actual use of the property ([[elazar2021amnesic]], lines 36–42). The interventions on the probe directions are one way to turn decodability into evidence of use: Nanda et al. add their linear directions into each layer and confirm that the model uses the encoded board state for its predictions ([[nanda2023emergent]], Section 4.1). A linear probe's accuracy is an upper bound on what a linear readout extracts, so a low accuracy is not evidence that the property is absent: it may be present in a nonlinear form, as the absolute-colour board state is. The target of the probe is a choice the interpreter makes, and the same representation can be linearly or nonlinearly decodable depending on it: Nanda et al. draw the lesson that how we choose to interpret linear or non-linear encodings can be relative to how we see the world ([[nanda2023emergent]], Section 6.1).

The information-theoretic reading has its own limit. The mutual information between a representation and a property is not known; a probe's cross-entropy is a lower bound on it, and the bound is tight only if the probe is close to the true conditional distribution, which is not known either. The estimate is therefore an estimate of a lower bound, and its value depends on the probe family. The paper that introduces it argues for the most complex probe that performs best, which is in tension with the preference for simple probes that the [[Linear representation hypothesis]] and the control-task literature rest on ([[pimentel2020information]], Section 2.3).

## Relation to other ideas

A linear probe is the measurement half of the [[Linear representation hypothesis]]: if a concept is a direction in the activation space, then a linear probe that reads the concept has that direction as its coefficients, and [[A concept direction acts as a linear probe]] shows that, under the hypothesis, the direction of the probe is the concept's unembedding direction. The hypothesis is what makes the probe's coefficients meaningful beyond accuracy: they are not just a fit, but a direction in the space the model computes in.

The probe is also the readout that [[Steering vectors]] write against. A linear probe reads a property by projecting onto a direction; a steering vector changes a property by adding a direction to the activation. [[park2023linear]] proves that under the causal inner product the two are the same vector: its Theorem 3.2 maps the unembedding representation of a concept to its embedding representation, and its embedding representation is the direction whose addition changes the model's prediction of the concept (Theorem 2.5).

The question that probing leaves open is the one the causal methods address. [[Activation patching]] and [[Causal abstraction]] ask what the model does with the information, where a linear probe asks what is there to be read. The amnesic intervention of [[elazar2021amnesic]] removes a property from a representation in its linearly decodable form and measures the change in the model's own accuracy, which is the complementary test: it asks not what a linear probe can read but what the prediction depends on. [[Probe accuracy does not track what BERT uses in word prediction]] shows that the two answers differ: probing beats majority on all six properties it reads, yet removing a property changes word-prediction accuracy by amounts that do not track the probe's accuracy — a drop from $87.0$ points for dependency information to a small gain of $0.32$ points for phrase-end — and the probe accuracy does not correlate with that drop (Spearman correlation of $8.5$, $p = 0.871$) ([[elazar2021amnesic]], Section 4).

The failure that probing is designed to catch is a finding that looks like a mechanism and is an artefact of the method, and a linear probe has two such ways, each measured by a different method. Control tasks measure how much of a probe's accuracy memorization can produce: the more a probe makes task output decisions independently of the linguistic properties of a representation, the less its accuracy reflects those properties ([[hewitt2019designing]], Section 2). Interventions measure whether the model uses the property: if a property is being used for a task, removing it should negatively influence the model's ability to solve the task ([[elazar2021amnesic]], Section 2). A linear probe's accuracy is the first half of the evidence; the second half is a control and an intervention.