---
type: concept
summary: In the transformers tested, factual recall runs through middle-layer MLPs at the last subject token, and weight edits change facts, though localization does not say which layer to edit and repeated editing degrades the model.
home: "[[Interpretability]]"
prerequisites: ["[[Transformers]]"]
architectures: ["[[Transformers]]"]
status: partial
review: draft
---

> [!claim]
> In the autoregressive transformers that have been tested, a factual association is recalled by middle-layer MLP computations at the last token of the subject, and a direct edit of those weights can change what the model says about the fact; but causal localization does not predict where an edit succeeds, and editing many facts in sequence makes the model forget.

A language model can complete "The Space Needle is located in the city of" with "Seattle", and [[meng2022locating]] shows that it can be made to complete it with another city by changing a few of its weights. **Factual recall and model editing** is the study of where in the network such a [[factual association]] is computed, and of whether changing that computation changes what the model knows. The question matters for two reasons: it is a test case for mechanistic interpretability, because a fact is a small, checkable behaviour, and it is the basis of methods that correct or update a model without retraining it.

The page follows one line of work. [[geva2021transformer]] reads a feed-forward layer as a key-value memory, with keys that match input patterns and values that predict the next token. [[meng2022locating]] uses [[causal tracing]] to locate factual recall in middle-layer MLP modules at the last subject token, and turns the finding into [[rank-one model editing]], which writes one fact into an MLP. [[meng2023mass]] spreads the same idea over several layers and edits thousands of facts at once. Two later papers set limits on what this shows: [[hase2023does]] finds that the layer where a fact is localized does not predict where editing it succeeds, and [[gupta2024model]] finds that repeated editing makes the model forget.

## Intuition

A transformer reads a prompt and produces a distribution over the next token. In the middle of the network, each token's hidden state passes through attention, which moves information between positions, and a position-wise MLP, which transforms the state at that position alone. If a fact is a property of the subject, the last token of the subject is a natural place for the model to look it up: by then the subject's tokens have been gathered, and the relation that follows selects which property to report. This is the site that [[meng2022locating]] locates by causal tracing.

The MLP is a natural place to store the lookup. Its first matrix turns the state into a vector of activations, one per unit, and its second matrix turns those activations into an output that is added back to the state. Read one unit at a time, the first matrix is a key that fires on a pattern in the input and the second is a value that contributes a distribution over the next token. [[geva2021transformer]] tests this reading on a 16-layer language model: the keys that fire most strongly on a set of training prefixes match human-recognizable patterns, and the values of the upper layers predict the token that follows the pattern.

![[Feed-forward layers store keys that match input patterns and values that predict the next token]]

The reading suggests a mechanism for a fact. The subject's last token produces a key; the MLP's value for that key adds the object to the residual stream; attention at later layers carries the object to the position where the next token is predicted. [[meng2022locating]] calls this the localized factual association hypothesis, and tests it in two ways: by tracing the causal effect of each hidden state on the prediction, and by writing a new value into the MLP and checking that the model reports it.

## The smallest model that shows it

The smallest model of the storage is a linear associative memory, the view that [[meng2022locating]] takes of an MLP's projection matrix. Take the matrix $W$ of one MLP, and read it as a map from a key to the value associated with it. If the keys already stored are the columns of a matrix $U$, the matrix that best reproduces their values is the least-squares solution, and a new key-value pair can be inserted by a rank-one change that satisfies the new pair while disturbing the old ones as little as possible.

![[Transformer feed-forward layer as a key-value memory]]

The rank-one update is the smallest edit that shows the idea. It needs a key, which [[meng2022locating]] takes from the subject's representation at the last subject token, and a value, which it finds by gradient descent so that the model predicts the new object. The update is then computed in closed form from the covariance of the stored keys.

![[Rank-one model editing]]

This is a model of how a fact could be written, not yet evidence that the model stores facts this way. The evidence is the causal trace and the edit experiments of [[meng2022locating]] below.

## Formal statement

The first result locates the computation. [[meng2022locating]] reports that, on 1,000 factual prompts that GPT-2 XL completes correctly, causal tracing finds an early site at the last subject token where restoring a single middle-layer state recovers a large part of the prediction, and the effect there is dominated by MLP contributions rather than attention. A late site at the final token is dominated by attention. The same early site appears in GPT-J, GPT-NeoX and smaller GPT-2 models, at different layers.

![[Causal tracing localizes factual recall to middle-layer MLPs at the last subject token]]

The second result shows that the located computation can be edited. [[meng2022locating]] reports that, on the [[CounterFact]] dataset, rank-one editing of one middle layer at the last subject token changes a counterfactual fact with both generalization to paraphrases and specificity to neighbouring subjects, and that it scores higher than fine-tuning, constrained fine-tuning and two hypernetwork editors.

![[Rank-one model editing inserts a counterfactual fact with generalization and specificity]]

The two results are measured differently: the first averages causal effects over prompts, and the second edits one fact at a time. Neither says that the fact is stored in one layer only. The first is an average over prompts, and [[meng2022locating]] reports cases in which the decisive token is not the last token of the subject. The second is a single edit at a time, and the paper says that it is a tool for understanding storage rather than a method for large-scale editing.

## Evidence and limits

The same associative-memory view can be turned into a batch update for many layers at once. [[meng2023mass]] derives a batch update for a linear associative memory, computes a target hidden state for each fact, and spreads the residual over the range of critical MLP layers. It reports editing 10,000 associations in one batch in GPT-J and GPT-NeoX, far beyond what sequential rank-one editing reaches.

![[MEMIT edits ten thousand factual associations at once]]

The localization result and the editing result answer different questions. [[hase2023does]] repeats causal tracing and rank-one editing on the same facts in GPT-J and finds that the tracing effect at a layer is essentially uncorrelated with the edit's success there. The choice of layer explains almost all of the variance in edit success, while the tracing effect explains 0.1% once the layer is known.

![[Causal localization does not predict where a factual edit succeeds]]

This does not refute the localization of recall. [[hase2023does]] says that the question "where is the fact carried in the forward pass?" and the question "where should I intervene to change what the model says?" have different answers. It suggests that many layers could store a fact, and that an edit to one layer can override information accumulated in another.

The editing results are also about a model that has not been edited before. When the same methods are applied repeatedly, the model degrades. [[gupta2024model]] edits GPT-2 XL and GPT-J one fact at a time with rank-one editing and MEMIT, and finds a gradual phase in which previously edited facts and downstream ability are lost, followed by a catastrophic phase at an inflection point where a single further edit can make the model forget most of its edited facts and fail its downstream tasks. The distance between the edited layers' weights and their original weights grows and then spikes at that point.

![[Sequential model editing leads to gradual and catastrophic forgetting]]

The evidence is therefore about short, directional subject-relation-object facts in English prompts, in models from 334 million to 20 billion parameters. The papers do not cover spatial or temporal reasoning, mathematics, linguistic or procedural knowledge, symmetric relations, or chat models. They do not show that a fact is stored in one place, and the causal-tracing result and the editing result measure different things.

## Relation to other ideas

The key-value reading of the MLP is an account of what a feed-forward layer computes; the [[Linear representation hypothesis]] is the broader claim that concepts are directions in a model's representation space. The keys and values of a feed-forward layer are directions of a particular kind, tied to a pattern and to a next-token distribution. Work on [[Sparse autoencoders]] and [[Probing]] asks what a representation contains; this page asks where a fact is computed and whether changing that computation changes the answer.

The methods are also a case study for [[Circuits and mechanistic interpretability]]. A circuit is a subgraph of the computation that carries out a behaviour. [[Indirect object identification]] is a circuit of attention heads in a small model; the factual-recall work looks instead at MLPs in larger models, and at a behaviour that is a single fact rather than a task.

The limits connect to [[Hallucination and calibration]]: the rank-one paper warns that a model edited this way will guess plausible new facts that have no basis in evidence and may be false. [[gupta2024model]] attributes the forgetting to the growing distance between the edited layers' weights and their original weights.

What remains open is the gap between the two questions. Causal tracing finds where a fact is carried; editing finds where a change is effective. [[hase2023does]] reports that the first does not predict the second, and the papers here give no rule for choosing the edit layer. The results are for a few models and one kind of fact, and no paper here reports a method that edits many facts in sequence without forgetting.
